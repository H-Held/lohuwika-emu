// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! One connection of the simulated controller: connection events, acknowledge
//! and retransmission, link layer control procedures, supervision timeout.
//! Both sides run on the same simulated clock, so there is no window widening.

use std::collections::VecDeque;

use super::controller::{FEATURES, status};
use super::pdu::{Frame, LinkData, MAX_OCTETS, MIN_OCTETS, MS, T_IFS, US, airtime, map_channel};

/// Role as in HCI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Central = 0,
    Peripheral = 1,
}

/// What the link asks the controller to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    /// Send the next frame after the interframe space.
    Answer,
    EndEvent,
    /// L2CAP bytes for the host. `start`: first fragment.
    Data {
        start: bool,
        bytes: Vec<u8>,
    },
    /// This many packets of the host are acknowledged.
    Completed(u8),
    Version {
        version: u8,
        company: u16,
        subversion: u16,
    },
    Features(u64),
    Updated {
        interval: u16,
        latency: u16,
        timeout: u16,
    },
    DataLength {
        tx: u16,
        rx: u16,
    },
    Close(u8),
}

/// Control PDU opcodes.
mod ll {
    pub const CONNECTION_UPDATE_IND: u8 = 0x00;
    pub const CHANNEL_MAP_IND: u8 = 0x01;
    pub const TERMINATE_IND: u8 = 0x02;
    pub const UNKNOWN_RSP: u8 = 0x07;
    pub const FEATURE_REQ: u8 = 0x08;
    pub const FEATURE_RSP: u8 = 0x09;
    pub const VERSION_IND: u8 = 0x0c;
    pub const PERIPHERAL_FEATURE_REQ: u8 = 0x0e;
    pub const PING_REQ: u8 = 0x12;
    pub const PING_RSP: u8 = 0x13;
    pub const LENGTH_REQ: u8 = 0x14;
    pub const LENGTH_RSP: u8 = 0x15;
}

/// LLID of a data channel frame.
const CONTINUE: u8 = 1;
const START: u8 = 2;
const CONTROL: u8 = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Packet {
    llid: u8,
    bytes: Vec<u8>,
    /// Last fragment of a host packet.
    completes: bool,
}

#[derive(Clone, Copy, Debug)]
struct Update {
    instant: u16,
    interval: u16,
    latency: u16,
    timeout: u16,
}

pub struct Link {
    pub handle: u16,
    pub role: Role,
    data: LinkData,
    /// Number of the next connection event and its time.
    counter: u16,
    anchor: u64,
    /// Number of the current one.
    current: u16,
    unmapped: u8,
    channel: u8,
    opened: u64,
    last_heard: Option<u64>,
    rssi: f64,
    sn: u8,
    nesn: u8,
    /// Sent, not acknowledged.
    flight: Option<Packet>,
    queue: VecDeque<Packet>,
    /// A frame is due in this event: the central's first, or an answer.
    to_send: bool,
    peer_more: bool,
    sent_more: bool,
    update: Option<Update>,
    channels: Option<(u16, [u8; 5])>,
    terminating: bool,
    /// The peer ended the link: close after the acknowledge.
    closing: Option<u8>,
    version: Option<(u8, u16, u16)>,
    version_sent: bool,
    version_asked: bool,
    features: Option<u64>,
    features_asked: bool,
    local_octets: u16,
    tx_octets: u16,
    rx_octets: u16,
    length_sent: bool,
}

const SLOT: u64 = 1_250 * US;

fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

/// `a` is at or after `b` on the 16 bit event counter.
const fn reached(a: u16, b: u16) -> bool {
    a.wrapping_sub(b) < 0x8000
}

impl Link {
    /// `end`: end of CONNECT_IND. `octets`: suggested largest payload.
    pub fn new(handle: u16, role: Role, data: LinkData, end: u64, octets: u16) -> Self {
        let mut link = Self {
            handle,
            role,
            data,
            counter: 0,
            anchor: end + SLOT + u64::from(data.win_offset) * SLOT,
            current: 0,
            unmapped: 0,
            channel: 0,
            opened: end,
            last_heard: None,
            rssi: -127.0,
            sn: 0,
            nesn: 0,
            flight: None,
            queue: VecDeque::new(),
            to_send: false,
            peer_more: false,
            sent_more: false,
            update: None,
            channels: None,
            terminating: false,
            closing: None,
            version: None,
            version_sent: false,
            version_asked: false,
            features: None,
            features_asked: false,
            local_octets: octets,
            tx_octets: u16::from(MIN_OCTETS),
            rx_octets: u16::from(MIN_OCTETS),
            length_sent: false,
        };
        if octets > u16::from(MIN_OCTETS) {
            link.ask_length();
        }
        link
    }

    pub const fn aa(&self) -> u32 {
        self.data.aa
    }

    pub const fn channel(&self) -> u8 {
        self.channel
    }

    pub const fn rssi(&self) -> f64 {
        self.rssi
    }

    /// Time of the next connection event.
    pub const fn anchor(&self) -> u64 {
        self.anchor
    }

    /// Time the link is lost if nothing is heard until then.
    pub fn expires(&self) -> u64 {
        match self.last_heard {
            Some(time) => time + u64::from(self.data.timeout) * 10 * MS,
            // Not established within 6 connection events.
            None => self.opened + SLOT + 6 * u64::from(self.data.interval) * SLOT,
        }
    }

    pub const fn expiry_reason(&self) -> u8 {
        if self.terminating {
            status::LOCAL_HOST_TERMINATED
        } else if let Some(reason) = self.closing {
            reason
        } else if self.last_heard.is_none() {
            status::FAILED_TO_ESTABLISH
        } else {
            status::CONNECTION_TIMEOUT
        }
    }

    pub fn next(&self) -> u64 {
        self.anchor.min(self.expires())
    }

    pub const fn closing(&self) -> Option<u8> {
        self.closing
    }

    // ----------------------------------------------------------- events

    /// The connection event at the anchor begins; plans the next one.
    pub fn begin(&mut self) -> Vec<Order> {
        let mut orders = Vec::new();
        if let Some(update) = self.update
            && reached(self.counter, update.instant)
        {
            self.update = None;
            self.data.interval = update.interval;
            self.data.latency = update.latency;
            self.data.timeout = update.timeout;
            orders.push(Order::Updated {
                interval: update.interval,
                latency: update.latency,
                timeout: update.timeout,
            });
        }
        if let Some((instant, map)) = self.channels
            && reached(self.counter, instant)
        {
            self.channels = None;
            self.data.channels = map;
        }
        self.current = self.counter;
        self.counter = self.counter.wrapping_add(1);
        self.anchor += u64::from(self.data.interval) * SLOT;
        self.unmapped = (self.unmapped + self.data.hop) % 37;
        self.channel = map_channel(self.unmapped, &self.data.channels);
        self.to_send = self.role == Role::Central;
        self.peer_more = false;
        orders
    }

    /// The next frame of this event and whether it is the last one;
    /// `None`: the peer was silent.
    pub fn transmit(&mut self, now: u64) -> Option<(Frame, bool)> {
        if !std::mem::take(&mut self.to_send) {
            return None;
        }
        if self.flight.is_none() {
            self.flight = Some(self.queue.pop_front().unwrap_or(Packet {
                llid: CONTINUE,
                bytes: Vec::new(),
                completes: false,
            }));
        }
        let packet = self.flight.clone()?;
        // One more exchange of the longest frames must fit.
        let full = airtime(usize::from(MAX_OCTETS));
        let end = now + airtime(packet.bytes.len());
        let room = end + 2 * T_IFS + 2 * full + T_IFS < self.anchor;
        let more = room && !self.queue.is_empty();
        let header = packet.llid | self.nesn << 2 | self.sn << 3 | u8::from(more) << 4;
        self.sent_more = more;
        // The end of the link needs the acknowledge in this event.
        let ends = packet.llid == CONTROL && packet.bytes.first() == Some(&ll::TERMINATE_IND);
        let last = self.role == Role::Peripheral && !(more || ends || self.peer_more && room);
        let frame = Frame {
            aa: self.data.aa,
            header,
            payload: packet.bytes,
        };
        Some((frame, last))
    }

    /// A frame of the peer in this event, received until `now`.
    pub fn receive(&mut self, now: u64, frame: &Frame, dbm: f64) -> Vec<Order> {
        let mut orders = Vec::new();
        self.last_heard = Some(now);
        self.rssi = dbm;
        let (nesn, sn) = (frame.header >> 2 & 1, frame.header >> 3 & 1);
        self.peer_more = frame.header >> 4 & 1 != 0;
        let mut closed = None;
        if nesn != self.sn {
            self.sn ^= 1;
            if let Some(packet) = self.flight.take() {
                if packet.completes {
                    orders.push(Order::Completed(1));
                }
                if packet.llid == CONTROL && packet.bytes.first() == Some(&ll::TERMINATE_IND) {
                    closed = Some(status::LOCAL_HOST_TERMINATED);
                }
            }
        }
        if sn == self.nesn {
            self.nesn ^= 1;
            match frame.header & 3 {
                CONTROL => orders.extend(self.control(&frame.payload)),
                llid if !frame.payload.is_empty() => orders.push(Order::Data {
                    start: llid == START,
                    bytes: frame.payload.clone(),
                }),
                _ => {}
            }
        }
        if let Some(reason) = closed {
            orders.push(Order::Close(reason));
            return orders;
        }
        let answer = match self.role {
            Role::Peripheral => true,
            Role::Central => {
                let full = airtime(usize::from(MAX_OCTETS));
                let more = self.peer_more || self.sent_more || self.closing.is_some();
                more && now + 3 * T_IFS + 2 * full < self.anchor
            }
        };
        if answer {
            self.to_send = true;
            orders.push(Order::Answer);
        } else {
            orders.push(Order::EndEvent);
        }
        orders
    }

    // ---------------------------------------------------------- packets

    /// L2CAP bytes of the host. `start`: first fragment of a packet.
    pub fn queue_data(&mut self, start: bool, bytes: &[u8]) {
        let count = bytes.len().div_ceil(usize::from(self.tx_octets));
        for (index, part) in bytes.chunks(usize::from(self.tx_octets)).enumerate() {
            self.queue.push_back(Packet {
                llid: if start && index == 0 { START } else { CONTINUE },
                bytes: part.to_vec(),
                completes: index + 1 == count,
            });
        }
    }

    /// Control packets go before waiting data of the host.
    fn queue_control(&mut self, opcode: u8, rest: &[u8]) {
        let mut bytes = vec![opcode];
        bytes.extend(rest);
        let at = self.queue.iter().take_while(|p| p.llid == CONTROL).count();
        self.queue.insert(
            at,
            Packet {
                llid: CONTROL,
                bytes,
                completes: false,
            },
        );
    }

    pub fn terminate(&mut self, reason: u8) {
        if !self.terminating {
            self.terminating = true;
            self.queue_control(ll::TERMINATE_IND, &[reason]);
        }
    }

    pub fn ask_version(&mut self) -> Vec<Order> {
        if let Some((version, company, subversion)) = self.version {
            return vec![Order::Version {
                version,
                company,
                subversion,
            }];
        }
        self.version_asked = true;
        self.send_version();
        Vec::new()
    }

    fn send_version(&mut self) {
        if !std::mem::replace(&mut self.version_sent, true) {
            self.queue_control(ll::VERSION_IND, &[8, 0xff, 0xff, 0, 0]);
        }
    }

    pub fn ask_features(&mut self) -> Vec<Order> {
        if let Some(features) = self.features {
            return vec![Order::Features(features)];
        }
        if !std::mem::replace(&mut self.features_asked, true) {
            let opcode = match self.role {
                Role::Central => ll::FEATURE_REQ,
                Role::Peripheral => ll::PERIPHERAL_FEATURE_REQ,
            };
            self.queue_control(opcode, &FEATURES.to_le_bytes());
        }
        Vec::new()
    }

    /// Central: new parameters 6 events from now; false: one is pending.
    pub fn update(&mut self, interval: u16, latency: u16, timeout: u16) -> bool {
        if self.update.is_some() {
            return false;
        }
        let instant = self.counter.wrapping_add(6).wrapping_add(self.data.latency);
        let update = Update {
            instant,
            interval,
            latency,
            timeout,
        };
        let mut rest = vec![1];
        for value in [0, interval, latency, timeout, instant] {
            rest.extend(value.to_le_bytes());
        }
        self.queue_control(ll::CONNECTION_UPDATE_IND, &rest);
        self.update = Some(update);
        true
    }

    pub fn set_data_length(&mut self, octets: u16) -> Vec<Order> {
        self.local_octets = octets;
        self.ask_length();
        Vec::new()
    }

    fn ask_length(&mut self) {
        if !std::mem::replace(&mut self.length_sent, true) {
            self.queue_length(ll::LENGTH_REQ);
        }
    }

    fn queue_length(&mut self, opcode: u8) {
        let rx = u16::from(MAX_OCTETS);
        let mut rest = Vec::new();
        for value in [
            rx,
            (rx + 14) * 8,
            self.local_octets,
            (self.local_octets + 14) * 8,
        ] {
            rest.extend(value.to_le_bytes());
        }
        self.queue_control(opcode, &rest);
    }

    fn control(&mut self, bytes: &[u8]) -> Vec<Order> {
        let Some((&opcode, rest)) = bytes.split_first() else {
            return Vec::new();
        };
        let central = self.role == Role::Central;
        match (opcode, rest.len()) {
            (ll::TERMINATE_IND, 1) => self.closing = Some(rest[0]),
            // Every central here sends window offset 0.
            (ll::CONNECTION_UPDATE_IND, 11) if !central => {
                self.update = Some(Update {
                    interval: word(rest, 3).max(6),
                    latency: word(rest, 5),
                    timeout: word(rest, 7).max(10),
                    instant: word(rest, 9),
                });
            }
            (ll::CHANNEL_MAP_IND, 7) if !central => {
                let mut map = [0; 5];
                map.copy_from_slice(&rest[..5]);
                self.channels = Some((word(rest, 5), map));
            }
            (ll::FEATURE_REQ | ll::PERIPHERAL_FEATURE_REQ | ll::FEATURE_RSP, 8) => {
                let mut value = [0; 8];
                value.copy_from_slice(rest);
                let features = u64::from_le_bytes(value);
                self.features = Some(features);
                if opcode != ll::FEATURE_RSP {
                    self.queue_control(ll::FEATURE_RSP, &FEATURES.to_le_bytes());
                }
                if std::mem::take(&mut self.features_asked) {
                    return vec![Order::Features(features)];
                }
            }
            (ll::VERSION_IND, 5) => {
                let version = (rest[0], word(rest, 1), word(rest, 3));
                self.version = Some(version);
                self.send_version();
                if std::mem::take(&mut self.version_asked) {
                    return self.ask_version();
                }
            }
            (ll::PING_REQ, 0) => self.queue_control(ll::PING_RSP, &[]),
            (ll::PING_RSP, 0) | (ll::UNKNOWN_RSP, 1) => {}
            (ll::LENGTH_REQ | ll::LENGTH_RSP, 8) => {
                if opcode == ll::LENGTH_REQ {
                    self.queue_length(ll::LENGTH_RSP);
                }
                let tx = self.local_octets.min(word(rest, 0)).max(27);
                let rx = word(rest, 4).clamp(27, u16::from(MAX_OCTETS));
                if (tx, rx) != (self.tx_octets, self.rx_octets) {
                    self.tx_octets = tx;
                    self.rx_octets = rx;
                    return vec![Order::DataLength { tx, rx }];
                }
            }
            _ => self.queue_control(ll::UNKNOWN_RSP, &[opcode]),
        }
        Vec::new()
    }
}
