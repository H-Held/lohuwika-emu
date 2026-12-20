// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Simulated LE controller: HCI (Bluetooth Core, volume 4 part E) towards
//! the host, link layer (volume 6 part B) towards the medium. Pure state
//! machine: packets, frames and times in, [`Action`]s out.
//!
//! One radio per controller, so one activity at a time. Connection events
//! go first, then advertising; scanning fills the rest. A connection event
//! that meets a busy radio is skipped, like on a real chip.

use std::collections::{BTreeSet, VecDeque};

use super::link::{Link, Order, Role};
use super::pdu::{self, Address, Frame, LinkData, MAX_OCTETS, MIN_OCTETS, MS, T_IFS, US};

/// HCI error codes.
pub mod status {
    pub const UNKNOWN_COMMAND: u8 = 0x01;
    pub const UNKNOWN_CONNECTION: u8 = 0x02;
    pub const CONNECTION_TIMEOUT: u8 = 0x08;
    pub const COMMAND_DISALLOWED: u8 = 0x0c;
    pub const UNSUPPORTED_FEATURE: u8 = 0x11;
    pub const INVALID_PARAMETERS: u8 = 0x12;
    pub const REMOTE_USER_TERMINATED: u8 = 0x13;
    pub const LOCAL_HOST_TERMINATED: u8 = 0x16;
    pub const UNSUPPORTED_REMOTE_FEATURE: u8 = 0x1a;
    pub const ADVERTISING_TIMEOUT: u8 = 0x3c;
    pub const FAILED_TO_ESTABLISH: u8 = 0x3e;
}

/// H4 packet types.
pub const H4_COMMAND: u8 = 1;
pub const H4_ACL: u8 = 2;
pub const H4_EVENT: u8 = 4;

/// Command opcodes, named as in the specification.
mod op {
    pub const DISCONNECT: u16 = 0x0406;
    pub const READ_REMOTE_VERSION: u16 = 0x041d;
    pub const SET_EVENT_MASK: u16 = 0x0c01;
    pub const RESET: u16 = 0x0c03;
    pub const SET_EVENT_MASK_PAGE_2: u16 = 0x0c63;
    pub const READ_LOCAL_VERSION: u16 = 0x1001;
    pub const READ_LOCAL_COMMANDS: u16 = 0x1002;
    pub const READ_LOCAL_FEATURES: u16 = 0x1003;
    pub const READ_BUFFER_SIZE: u16 = 0x1005;
    pub const READ_BD_ADDR: u16 = 0x1009;
    pub const READ_RSSI: u16 = 0x1405;
    pub const LE_SET_EVENT_MASK: u16 = 0x2001;
    pub const LE_READ_BUFFER_SIZE: u16 = 0x2002;
    pub const LE_READ_LOCAL_FEATURES: u16 = 0x2003;
    pub const LE_SET_RANDOM_ADDRESS: u16 = 0x2005;
    pub const LE_SET_ADV_PARAMETERS: u16 = 0x2006;
    pub const LE_READ_ADV_TX_POWER: u16 = 0x2007;
    pub const LE_SET_ADV_DATA: u16 = 0x2008;
    pub const LE_SET_SCAN_RESPONSE: u16 = 0x2009;
    pub const LE_SET_ADV_ENABLE: u16 = 0x200a;
    pub const LE_SET_SCAN_PARAMETERS: u16 = 0x200b;
    pub const LE_SET_SCAN_ENABLE: u16 = 0x200c;
    pub const LE_CREATE_CONNECTION: u16 = 0x200d;
    pub const LE_CREATE_CONNECTION_CANCEL: u16 = 0x200e;
    pub const LE_READ_ACCEPT_LIST_SIZE: u16 = 0x200f;
    pub const LE_CLEAR_ACCEPT_LIST: u16 = 0x2010;
    pub const LE_ADD_ACCEPT_LIST: u16 = 0x2011;
    pub const LE_REMOVE_ACCEPT_LIST: u16 = 0x2012;
    pub const LE_CONNECTION_UPDATE: u16 = 0x2013;
    pub const LE_READ_CHANNEL_MAP: u16 = 0x2015;
    pub const LE_READ_REMOTE_FEATURES: u16 = 0x2016;
    pub const LE_RAND: u16 = 0x2018;
    pub const LE_READ_STATES: u16 = 0x201c;
    pub const LE_SET_DATA_LENGTH: u16 = 0x2022;
    pub const LE_READ_DEFAULT_DATA_LENGTH: u16 = 0x2023;
    pub const LE_WRITE_DEFAULT_DATA_LENGTH: u16 = 0x2024;
    pub const LE_ADD_RESOLVING_LIST: u16 = 0x2027;
    pub const LE_REMOVE_RESOLVING_LIST: u16 = 0x2028;
    pub const LE_CLEAR_RESOLVING_LIST: u16 = 0x2029;
    pub const LE_READ_RESOLVING_LIST_SIZE: u16 = 0x202a;
    pub const LE_SET_RESOLUTION_ENABLE: u16 = 0x202d;
    pub const LE_SET_RPA_TIMEOUT: u16 = 0x202e;
    pub const LE_READ_MAX_DATA_LENGTH: u16 = 0x202f;
    pub const LE_SET_PRIVACY_MODE: u16 = 0x204e;

    /// Supported commands: (opcode, octet, bit) of the bit mask. Some have
    /// no bit of their own here: not listed.
    pub const BITS: [(u16, usize, u8); 39] = [
        (DISCONNECT, 0, 5),
        (READ_REMOTE_VERSION, 2, 7),
        (SET_EVENT_MASK, 5, 6),
        (RESET, 5, 7),
        (READ_LOCAL_VERSION, 14, 3),
        (READ_LOCAL_FEATURES, 14, 5),
        (READ_BUFFER_SIZE, 14, 7),
        (READ_BD_ADDR, 15, 1),
        (READ_RSSI, 15, 5),
        (SET_EVENT_MASK_PAGE_2, 22, 2),
        (LE_SET_EVENT_MASK, 25, 0),
        (LE_READ_BUFFER_SIZE, 25, 1),
        (LE_READ_LOCAL_FEATURES, 25, 2),
        (LE_SET_RANDOM_ADDRESS, 25, 4),
        (LE_SET_ADV_PARAMETERS, 25, 5),
        (LE_READ_ADV_TX_POWER, 25, 6),
        (LE_SET_ADV_DATA, 25, 7),
        (LE_SET_SCAN_RESPONSE, 26, 0),
        (LE_SET_ADV_ENABLE, 26, 1),
        (LE_SET_SCAN_PARAMETERS, 26, 2),
        (LE_SET_SCAN_ENABLE, 26, 3),
        (LE_CREATE_CONNECTION, 26, 4),
        (LE_CREATE_CONNECTION_CANCEL, 26, 5),
        (LE_READ_ACCEPT_LIST_SIZE, 26, 6),
        (LE_CLEAR_ACCEPT_LIST, 26, 7),
        (LE_ADD_ACCEPT_LIST, 27, 0),
        (LE_REMOVE_ACCEPT_LIST, 27, 1),
        (LE_CONNECTION_UPDATE, 27, 2),
        (LE_READ_CHANNEL_MAP, 27, 4),
        (LE_READ_REMOTE_FEATURES, 27, 5),
        (LE_RAND, 27, 7),
        (LE_READ_STATES, 28, 3),
        (LE_SET_DATA_LENGTH, 33, 6),
        (LE_READ_DEFAULT_DATA_LENGTH, 33, 7),
        (LE_WRITE_DEFAULT_DATA_LENGTH, 34, 0),
        (LE_ADD_RESOLVING_LIST, 34, 3),
        (LE_REMOVE_RESOLVING_LIST, 34, 4),
        (LE_READ_MAX_DATA_LENGTH, 35, 3),
        (LE_SET_PRIVACY_MODE, 39, 2),
    ];
}

const ACL_LENGTH: u16 = 251;
const ACL_PACKETS: u8 = 12;
const ACCEPT_LIST: usize = 12;
const MAX_LINKS: usize = 9;
/// Company of the simulated controller: 0xffff, "no company".
const COMPANY: u16 = 0xffff;
/// Bluetooth 4.2: LE 1M, data length extension, no LE 2M.
const VERSION: u8 = 8;
/// LE features: peripheral-initiated feature exchange, ping, data length
/// extension. No encryption.
pub const FEATURES: u64 = 0x38;
/// Wait for the start of an answer before the radio goes on.
const GUARD: u64 = 10 * US;

/// Link index and what it asks for.
type Orders = Option<(usize, Vec<Order>)>;

/// What the controller wants from its surroundings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Frame on the air now.
    Send { channel: u8, bytes: Vec<u8> },
    /// H4 packet for the host.
    Host(Vec<u8>),
    /// HCI command that does not exist here (once per opcode).
    Unsupported(u16),
}

#[derive(Clone, Debug)]
struct Advertising {
    interval: u16,
    kind: u8,
    own_random: bool,
    peer: Address,
    channels: u8,
    policy: u8,
    data: Vec<u8>,
    response: Vec<u8>,
    enabled: bool,
    next: u64,
    /// End of directed advertising with high duty cycle.
    stop: Option<u64>,
}

#[derive(Clone, Debug)]
struct Scanning {
    active: bool,
    interval: u16,
    window: u16,
    own_random: bool,
    policy: u8,
    filter: bool,
    enabled: bool,
    seen: BTreeSet<(u8, Address)>,
}

#[derive(Clone, Debug)]
struct Initiating {
    interval: u16,
    window: u16,
    /// `None`: every device on the accept list.
    peer: Option<Address>,
    own_random: bool,
    link: LinkData,
}

/// The radio's activity. `at`: time of the next step.
#[derive(Clone, Debug)]
enum Activity {
    Idle,
    /// Advertising: listening after the frame on this channel.
    Advertise {
        channel: u8,
        at: u64,
    },
    /// SCAN_RSP due at `at`.
    Respond {
        channel: u8,
        at: u64,
    },
    /// SCAN_REQ due at `at`, or its answer awaited until `at`.
    Request {
        channel: u8,
        at: u64,
        to: Address,
        sent: bool,
    },
    /// CONNECT_IND due at `at`.
    Connect {
        channel: u8,
        at: u64,
        to: Address,
    },
    /// Connection event of link `handle`; next step at `at`.
    Event {
        handle: u16,
        at: u64,
    },
    /// A frame that needs no answer is on the air until `at`.
    Sending {
        at: u64,
    },
}

pub struct Controller {
    public: Address,
    random: Address,
    event_mask: u64,
    le_mask: u64,
    accept: Vec<Address>,
    default_octets: u16,
    adv: Advertising,
    scan: Scanning,
    init: Option<Initiating>,
    links: Vec<Link>,
    next_handle: u16,
    activity: Activity,
    /// Scan or initiate channel and since when the radio listens on it.
    listening: Option<(u8, u64)>,
    rng: u64,
    actions: VecDeque<Action>,
    unsupported: BTreeSet<u16>,
    now: u64,
}

const fn advertising() -> Advertising {
    Advertising {
        interval: 0x800,
        kind: 0,
        own_random: false,
        peer: Address {
            random: false,
            bytes: [0; 6],
        },
        channels: 7,
        policy: 0,
        data: Vec::new(),
        response: Vec::new(),
        enabled: false,
        next: 0,
        stop: None,
    }
}

const fn scanning() -> Scanning {
    Scanning {
        active: false,
        interval: 16,
        window: 16,
        own_random: false,
        policy: 0,
        filter: false,
        enabled: false,
        seen: BTreeSet::new(),
    }
}

fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn address(random: u8, bytes: &[u8]) -> Address {
    let mut out = [0; 6];
    out.copy_from_slice(&bytes[..6]);
    Address {
        random: random & 1 != 0,
        bytes: out,
    }
}

fn rssi(dbm: f64) -> u8 {
    dbm.round().clamp(-127.0, 20.0) as i8 as u8
}

impl Controller {
    /// `public`: the device address, little endian.
    pub fn new(public: [u8; 6], seed: u64) -> Self {
        Self {
            public: Address {
                random: false,
                bytes: public,
            },
            random: Address {
                random: true,
                bytes: [0; 6],
            },
            event_mask: 0x1fff_ffff_ffff,
            le_mask: 0x1f,
            accept: Vec::new(),
            default_octets: u16::from(MIN_OCTETS),
            adv: advertising(),
            scan: scanning(),
            init: None,
            links: Vec::new(),
            next_handle: 0,
            activity: Activity::Idle,
            listening: None,
            rng: seed | 1,
            actions: VecDeque::new(),
            unsupported: BTreeSet::new(),
            now: 0,
        }
    }

    pub fn take_action(&mut self) -> Option<Action> {
        self.actions.pop_front()
    }

    /// Anything that uses the radio.
    pub fn active(&self) -> bool {
        self.adv.enabled || self.scan.enabled || self.init.is_some() || !self.links.is_empty()
    }

    /// Channel the radio listens on now.
    pub fn channel(&self) -> Option<u8> {
        self.listening.map(|(channel, _)| channel)
    }

    fn random(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    const fn own(&self, random: bool) -> Address {
        if random { self.random } else { self.public }
    }

    // ------------------------------------------------------------- time

    /// Next time [`Controller::tick`] has something to do.
    pub fn next(&self) -> Option<u64> {
        let mut next = match &self.activity {
            Activity::Idle => None,
            Activity::Advertise { at, .. }
            | Activity::Respond { at, .. }
            | Activity::Request { at, .. }
            | Activity::Connect { at, .. }
            | Activity::Event { at, .. }
            | Activity::Sending { at } => Some(*at),
        };
        let mut add = |time: u64| next = Some(next.map_or(time, |n: u64| n.min(time)));
        if self.adv.enabled {
            add(self.adv.next);
        }
        for link in &self.links {
            add(link.next());
        }
        if matches!(self.activity, Activity::Idle)
            && let Some((interval, window)) = self.scan_plan()
        {
            add(scan_edge(self.now, interval, window));
        }
        next
    }

    /// Does everything due at `now`. Call [`Controller::next`] again after it.
    pub fn tick(&mut self, now: u64) {
        self.now = now;
        // Bounded: every step moves its time forward.
        while self.step() {}
        self.listen();
    }

    /// One due step; false: nothing due.
    fn step(&mut self) -> bool {
        let now = self.now;
        let due = match &self.activity {
            Activity::Idle => false,
            Activity::Advertise { at, .. }
            | Activity::Respond { at, .. }
            | Activity::Request { at, .. }
            | Activity::Connect { at, .. }
            | Activity::Event { at, .. }
            | Activity::Sending { at } => *at <= now,
        };
        if due {
            self.activity_step();
            return true;
        }
        if let Some(index) = self.links.iter().position(|l| l.expires() <= now) {
            let reason = self.links[index].expiry_reason();
            self.close(index, reason);
            return true;
        }
        if let Some(index) = self.links.iter().position(|l| l.anchor() <= now) {
            self.start_event(index);
            return true;
        }
        if self.adv.enabled && self.adv.next <= now {
            self.start_advertising_event();
            return true;
        }
        false
    }

    /// The activity reached its time.
    fn activity_step(&mut self) {
        match std::mem::replace(&mut self.activity, Activity::Idle) {
            Activity::Idle | Activity::Sending { .. } => {}
            Activity::Advertise { channel, .. } => self.advertise_after(channel),
            Activity::Respond { channel, .. } => {
                let own = self.own(self.adv.own_random);
                let frame = Frame::advertising(pdu::SCAN_RSP, own, None, &self.adv.response);
                self.send(channel, &frame);
                let at = self.now + pdu::airtime(frame.payload.len());
                self.activity = Activity::Advertise { channel, at };
            }
            Activity::Request {
                channel, to, sent, ..
            } => {
                if sent {
                    return; // no answer
                }
                let own = self.own(self.scan.own_random);
                let frame = Frame::advertising(pdu::SCAN_REQ, own, Some(to), &[]);
                self.send(channel, &frame);
                let end = self.now + pdu::airtime(12);
                self.activity = Activity::Request {
                    channel,
                    at: end + T_IFS + pdu::airtime(6 + 31) + GUARD,
                    to,
                    sent: true,
                };
            }
            Activity::Connect { channel, to, .. } => self.send_connect(channel, to),
            Activity::Event { handle, .. } => self.event_step(handle),
        }
    }

    // ------------------------------------------------------ advertising

    fn start_advertising_event(&mut self) {
        if let Some(stop) = self.adv.stop
            && stop <= self.now
        {
            self.adv.enabled = false;
            self.connection_complete_error(status::ADVERTISING_TIMEOUT);
            return;
        }
        let delay = if self.adv.kind == 1 {
            3_750 * US
        } else {
            // advDelay: 0 to 10 ms.
            u64::from(self.adv.interval) * 625 * US + self.random() % 10_000 * US
        };
        if !matches!(self.activity, Activity::Idle) || !self.free_for(5 * MS) {
            self.adv.next = self.now + 2 * MS;
            return;
        }
        self.adv.next = self.now + delay;
        self.advertise_after(36);
    }

    /// Next advertising channel after `channel`, or the end of the event.
    fn advertise_after(&mut self, channel: u8) {
        let Some(channel) =
            (channel + 1..40).find(|c| self.adv.enabled && self.adv.channels >> (c - 37) & 1 != 0)
        else {
            return;
        };
        let kind = match self.adv.kind {
            0 => pdu::ADV_IND,
            2 => pdu::ADV_SCAN_IND,
            3 => pdu::ADV_NONCONN_IND,
            _ => pdu::ADV_DIRECT_IND,
        };
        let own = self.own(self.adv.own_random);
        let frame = if kind == pdu::ADV_DIRECT_IND {
            Frame::advertising(kind, own, Some(self.adv.peer), &[])
        } else {
            Frame::advertising(kind, own, None, &self.adv.data)
        };
        self.send(channel, &frame);
        let end = self.now + pdu::airtime(frame.payload.len());
        // Room for the longest request, CONNECT_IND.
        let at = if kind == pdu::ADV_NONCONN_IND {
            end
        } else {
            end + T_IFS + pdu::airtime(34) + GUARD
        };
        self.activity = Activity::Advertise { channel, at };
    }

    /// No connection event within `span` from now.
    fn free_for(&self, span: u64) -> bool {
        self.links.iter().all(|l| l.anchor() > self.now + span)
    }

    // --------------------------------------------------------- scanning

    /// (interval, window) in ps of initiating or scanning, `None`: neither.
    fn scan_plan(&self) -> Option<(u64, u64)> {
        let (interval, window) = match &self.init {
            Some(init) => (init.interval, init.window),
            None if self.scan.enabled => (self.scan.interval, self.scan.window),
            None => return None,
        };
        let unit = 625 * US;
        Some((u64::from(interval) * unit, u64::from(window) * unit))
    }

    /// Sets the channel the radio listens on from now.
    fn listen(&mut self) {
        let wanted = match &self.activity {
            Activity::Advertise { channel, .. }
            | Activity::Respond { channel, .. }
            | Activity::Request { channel, .. }
            | Activity::Connect { channel, .. } => Some(*channel),
            Activity::Event { handle, .. } => self
                .links
                .iter()
                .find(|l| l.handle == *handle)
                .map(Link::channel),
            Activity::Sending { .. } => None,
            Activity::Idle => self.scan_plan().and_then(|(interval, window)| {
                let slot = self.now / interval;
                (self.now % interval < window).then_some(37 + (slot % 3) as u8)
            }),
        };
        if self.listening.map(|(channel, _)| channel) != wanted {
            self.listening = wanted.map(|channel| (channel, self.now));
        }
    }

    fn accepted(&self, policy: u8, who: Address) -> bool {
        policy & 1 == 0 || self.accept.contains(&who)
    }

    // ---------------------------------------------------------- receive

    /// A frame that arrived without error; it was on the air from `start`
    /// to `now`.
    pub fn receive(&mut self, now: u64, start: u64, channel: u8, bytes: &[u8], dbm: f64) {
        self.now = now;
        if self
            .listening
            .is_none_or(|(tuned, since)| tuned != channel || start < since)
        {
            return;
        }
        let Some(frame) = Frame::decode(bytes) else {
            return;
        };
        if let Activity::Event { handle, .. } = self.activity {
            let Some(index) = self.links.iter().position(|l| l.handle == handle) else {
                return;
            };
            if frame.aa == self.links[index].aa() {
                let orders = self.links[index].receive(now, &frame, dbm);
                self.obey(index, orders);
            }
            self.listen();
            return;
        }
        if frame.aa == pdu::ADV_AA && channel >= 37 {
            self.receive_advertising(channel, &frame, dbm);
            self.listen();
        }
    }

    fn receive_advertising(&mut self, channel: u8, frame: &Frame, dbm: f64) {
        let Some(sender) = frame.sender() else {
            return;
        };
        let now = self.now;
        match (&self.activity, frame.kind()) {
            (Activity::Advertise { .. }, pdu::SCAN_REQ) => {
                if frame.target() == Some(self.own(self.adv.own_random))
                    && matches!(self.adv.kind, 0 | 2)
                    && self.accepted(self.adv.policy, sender)
                {
                    self.activity = Activity::Respond {
                        channel,
                        at: now + T_IFS,
                    };
                }
            }
            (Activity::Advertise { .. }, pdu::CONNECT_IND) => {
                let for_me = frame.target() == Some(self.own(self.adv.own_random));
                let wanted = match self.adv.kind {
                    0 => self.accepted(self.adv.policy >> 1, sender),
                    1 | 4 => sender == self.adv.peer,
                    _ => false,
                };
                let data = frame.payload.get(12..).and_then(LinkData::decode);
                if let (true, true, Some(data)) = (for_me, wanted, data) {
                    self.adv.enabled = false;
                    self.activity = Activity::Idle;
                    self.open(Role::Peripheral, sender, data, now);
                }
            }
            (Activity::Request { to, sent: true, .. }, pdu::SCAN_RSP) if *to == sender => {
                self.activity = Activity::Idle;
                self.report(4, sender, &frame.payload[6..], dbm);
            }
            (
                Activity::Idle,
                kind @ (pdu::ADV_IND
                | pdu::ADV_DIRECT_IND
                | pdu::ADV_NONCONN_IND
                | pdu::ADV_SCAN_IND),
            ) => self.advertiser_heard(channel, kind, sender, frame, dbm),
            _ => {}
        }
    }

    fn advertiser_heard(
        &mut self,
        channel: u8,
        kind: u8,
        sender: Address,
        frame: &Frame,
        dbm: f64,
    ) {
        let at = self.now + T_IFS;
        if let Some(init) = &self.init {
            let connectable = kind == pdu::ADV_IND
                || kind == pdu::ADV_DIRECT_IND && frame.target() == Some(self.own(init.own_random));
            let wanted = init
                .peer
                .map_or_else(|| self.accept.contains(&sender), |peer| peer == sender);
            if connectable && wanted && self.free_for(2 * MS) {
                self.activity = Activity::Connect {
                    channel,
                    at,
                    to: sender,
                };
                return;
            }
        }
        if !self.scan.enabled || !self.accepted(self.scan.policy, sender) {
            return;
        }
        let (event, data) = match kind {
            pdu::ADV_IND => (0, &frame.payload[6..]),
            pdu::ADV_SCAN_IND => (2, &frame.payload[6..]),
            pdu::ADV_NONCONN_IND => (3, &frame.payload[6..]),
            _ if frame.target() == Some(self.own(self.scan.own_random)) => (1, &[][..]),
            _ => return,
        };
        self.report(event, sender, data, dbm);
        let scannable = matches!(kind, pdu::ADV_IND | pdu::ADV_SCAN_IND);
        let known = self.scan.filter && self.scan.seen.contains(&(4, sender));
        if scannable && self.scan.active && !known && self.free_for(2 * MS) {
            self.activity = Activity::Request {
                channel,
                at,
                to: sender,
                sent: false,
            };
        }
    }

    /// LE Advertising Report.
    fn report(&mut self, event: u8, who: Address, data: &[u8], dbm: f64) {
        if !self.scan.enabled {
            return;
        }
        if !self.scan.seen.insert((event, who)) && self.scan.filter {
            return;
        }
        let mut body = vec![1, event, u8::from(who.random)];
        body.extend(who.bytes);
        body.push(data.len() as u8);
        body.extend(data);
        body.push(rssi(dbm));
        self.le_event(0x02, &body);
    }

    // ------------------------------------------------------ connections

    fn send_connect(&mut self, channel: u8, to: Address) {
        let Some(mut init) = self.init.take() else {
            return;
        };
        let random = self.random();
        // Any value but the advertising one is good enough: 32 random bits.
        init.link.aa = (random as u32) ^ 0x5a5a_0001;
        init.link.hop = 5 + (random >> 40) as u8 % 12;
        let own = self.own(init.own_random);
        let frame = Frame::advertising(pdu::CONNECT_IND, own, Some(to), &init.link.encode());
        self.send(channel, &frame);
        let end = self.now + pdu::airtime(frame.payload.len());
        self.open(Role::Central, to, init.link, end);
        self.activity = Activity::Sending { at: end };
    }

    /// New link; `end`: end of CONNECT_IND.
    fn open(&mut self, role: Role, peer: Address, data: LinkData, end: u64) {
        let handle = self.next_handle;
        self.next_handle = (self.next_handle + 1) % 0x0e00;
        let link = Link::new(handle, role, data, end, self.default_octets);
        self.links.push(link);
        let mut body = vec![0];
        body.extend(handle.to_le_bytes());
        body.extend([role as u8, u8::from(peer.random)]);
        body.extend(peer.bytes);
        let enhanced = self.le_mask >> 9 & 1 != 0;
        if enhanced {
            body.extend([0; 12]); // no resolvable private addresses
        }
        for value in [data.interval, data.latency, data.timeout] {
            body.extend(value.to_le_bytes());
        }
        body.push(0);
        self.le_event(if enhanced { 0x0a } else { 0x01 }, &body);
    }

    fn connection_complete_error(&mut self, code: u8) {
        let enhanced = self.le_mask >> 9 & 1 != 0;
        let mut body = vec![0; if enhanced { 30 } else { 18 }];
        body[0] = code;
        self.le_event(if enhanced { 0x0a } else { 0x01 }, &body);
    }

    fn close(&mut self, index: usize, reason: u8) {
        let link = self.links.remove(index);
        if matches!(self.activity, Activity::Event { handle, .. } if handle == link.handle) {
            self.activity = Activity::Idle;
        }
        let [low, high] = link.handle.to_le_bytes();
        self.event(0x05, &[0, low, high, reason]);
    }

    fn start_event(&mut self, index: usize) {
        let idle = matches!(self.activity, Activity::Idle);
        let preempt = matches!(
            self.activity,
            Activity::Advertise { .. }
                | Activity::Respond { .. }
                | Activity::Request { .. }
                | Activity::Connect { .. }
        );
        let updates = self.links[index].begin();
        self.obey(index, updates);
        if !idle && !preempt {
            return; // the radio is busy: event skipped
        }
        let handle = self.links[index].handle;
        self.activity = Activity::Event {
            handle,
            at: self.now,
        };
        if self.links[index].role == Role::Peripheral {
            let at = self.now + pdu::airtime(usize::from(MAX_OCTETS)) + GUARD;
            self.activity = Activity::Event { handle, at };
        }
    }

    /// The event of link `handle` reached its time: send, or the peer was
    /// silent.
    fn event_step(&mut self, handle: u16) {
        let Some(index) = self.links.iter().position(|l| l.handle == handle) else {
            return;
        };
        let Some((frame, last)) = self.links[index].transmit(self.now) else {
            return; // nothing heard: the event ends
        };
        let channel = self.links[index].channel();
        self.send(channel, &frame);
        let end = self.now + pdu::airtime(frame.payload.len());
        if let Some(reason) = self.links[index].closing() {
            self.close(index, reason);
            self.activity = Activity::Sending { at: end };
            return;
        }
        self.activity = if last {
            Activity::Sending { at: end }
        } else {
            Activity::Event {
                handle,
                at: end + T_IFS + pdu::airtime(usize::from(MAX_OCTETS)) + GUARD,
            }
        };
    }

    /// Does what link `index` asks for.
    fn obey(&mut self, index: usize, orders: Vec<Order>) {
        let handle = self.links[index].handle;
        let [low, high] = handle.to_le_bytes();
        for order in orders {
            match order {
                Order::Answer => {
                    self.activity = Activity::Event {
                        handle,
                        at: self.now + T_IFS,
                    };
                }
                Order::EndEvent => self.activity = Activity::Idle,
                Order::Data { start, bytes } => {
                    let flags = if start { 0x20 } else { 0x10 };
                    let mut packet = vec![H4_ACL, low, high | flags];
                    packet.extend((bytes.len() as u16).to_le_bytes());
                    packet.extend(bytes);
                    self.actions.push_back(Action::Host(packet));
                }
                Order::Completed(count) => {
                    self.event(0x13, &[1, low, high, count, 0]);
                }
                Order::Version {
                    version,
                    company,
                    subversion,
                } => {
                    let mut body = vec![0, low, high, version];
                    body.extend(company.to_le_bytes());
                    body.extend(subversion.to_le_bytes());
                    self.event(0x0c, &body);
                }
                Order::Features(features) => {
                    let mut body = vec![0, low, high];
                    body.extend(features.to_le_bytes());
                    self.le_event(0x04, &body);
                }
                Order::Updated {
                    interval,
                    latency,
                    timeout,
                } => {
                    let mut body = vec![0, low, high];
                    for value in [interval, latency, timeout] {
                        body.extend(value.to_le_bytes());
                    }
                    self.le_event(0x03, &body);
                }
                Order::DataLength { tx, rx } => {
                    let mut body = vec![low, high];
                    for octets in [tx, rx] {
                        body.extend(octets.to_le_bytes());
                        body.extend(data_time(octets).to_le_bytes());
                    }
                    self.le_event(0x07, &body);
                }
                Order::Close(reason) => {
                    self.close(index, reason);
                    return;
                }
            }
        }
    }

    // -------------------------------------------------------------- HCI

    fn send(&mut self, channel: u8, frame: &Frame) {
        self.actions.push_back(Action::Send {
            channel,
            bytes: frame.encode(),
        });
    }

    fn event(&mut self, code: u8, body: &[u8]) {
        // Command Complete, Command Status and Number Of Completed Packets
        // have no mask bit.
        let masked = !matches!(code, 0x0e | 0x0f | 0x13) && self.event_mask >> (code - 1) & 1 == 0;
        if masked {
            return;
        }
        let mut packet = vec![H4_EVENT, code, body.len() as u8];
        packet.extend(body);
        self.actions.push_back(Action::Host(packet));
    }

    fn le_event(&mut self, subevent: u8, body: &[u8]) {
        if self.le_mask >> (subevent - 1) & 1 == 0 {
            return;
        }
        let mut full = vec![subevent];
        full.extend(body);
        self.event(0x3e, &full);
    }

    fn complete(&mut self, opcode: u16, returned: &[u8]) {
        let [low, high] = opcode.to_le_bytes();
        let mut body = vec![1, low, high];
        body.extend(returned);
        self.event(0x0e, &body);
    }

    fn command_status(&mut self, opcode: u16, code: u8) {
        let [low, high] = opcode.to_le_bytes();
        self.event(0x0f, &[code, 1, low, high]);
    }

    /// H4 packet of the host at `now`; false: no H4 command or ACL packet.
    pub fn host(&mut self, now: u64, packet: &[u8]) -> bool {
        self.now = now;
        let known = match packet {
            [H4_COMMAND, low, high, len, parameters @ ..]
                if parameters.len() == usize::from(*len) =>
            {
                self.command(u16::from_le_bytes([*low, *high]), parameters);
                true
            }
            [H4_ACL, low, high, len_low, len_high, data @ ..]
                if data.len() == usize::from(u16::from_le_bytes([*len_low, *len_high]))
                    && !data.is_empty()
                    && data.len() <= usize::from(ACL_LENGTH) =>
            {
                let handle = u16::from_le_bytes([*low, *high & 0x0f]);
                let first = *high >> 4 & 3 != 1;
                if let Some(link) = self.links.iter_mut().find(|l| l.handle == handle) {
                    link.queue_data(first, data);
                }
                true
            }
            _ => false,
        };
        self.listen();
        known
    }

    fn command(&mut self, opcode: u16, p: &[u8]) {
        let length = match opcode {
            op::RESET
            | op::READ_LOCAL_VERSION
            | op::READ_LOCAL_COMMANDS
            | op::READ_LOCAL_FEATURES
            | op::READ_BUFFER_SIZE
            | op::READ_BD_ADDR
            | op::LE_READ_BUFFER_SIZE
            | op::LE_READ_LOCAL_FEATURES
            | op::LE_READ_ADV_TX_POWER
            | op::LE_CREATE_CONNECTION_CANCEL
            | op::LE_READ_ACCEPT_LIST_SIZE
            | op::LE_CLEAR_ACCEPT_LIST
            | op::LE_RAND
            | op::LE_READ_STATES
            | op::LE_READ_DEFAULT_DATA_LENGTH
            | op::LE_CLEAR_RESOLVING_LIST
            | op::LE_READ_RESOLVING_LIST_SIZE
            | op::LE_READ_MAX_DATA_LENGTH => 0,
            op::LE_SET_ADV_ENABLE | op::LE_SET_RESOLUTION_ENABLE => 1,
            op::READ_REMOTE_VERSION
            | op::READ_RSSI
            | op::LE_SET_SCAN_ENABLE
            | op::LE_READ_CHANNEL_MAP
            | op::LE_READ_REMOTE_FEATURES
            | op::LE_SET_RPA_TIMEOUT => 2,
            op::DISCONNECT => 3,
            op::LE_WRITE_DEFAULT_DATA_LENGTH => 4,
            op::LE_SET_RANDOM_ADDRESS | op::LE_SET_DATA_LENGTH => 6,
            op::LE_SET_SCAN_PARAMETERS
            | op::LE_ADD_ACCEPT_LIST
            | op::LE_REMOVE_ACCEPT_LIST
            | op::LE_REMOVE_RESOLVING_LIST => 7,
            op::SET_EVENT_MASK
            | op::SET_EVENT_MASK_PAGE_2
            | op::LE_SET_EVENT_MASK
            | op::LE_SET_PRIVACY_MODE => 8,
            op::LE_CONNECTION_UPDATE => 14,
            op::LE_SET_ADV_PARAMETERS => 15,
            op::LE_CREATE_CONNECTION => 25,
            op::LE_SET_ADV_DATA | op::LE_SET_SCAN_RESPONSE => 32,
            op::LE_ADD_RESOLVING_LIST => 39,
            _ => {
                if self.unsupported.insert(opcode) {
                    self.actions.push_back(Action::Unsupported(opcode));
                }
                return self.command_status(opcode, status::UNKNOWN_COMMAND);
            }
        };
        let with_status = matches!(
            opcode,
            op::DISCONNECT
                | op::READ_REMOTE_VERSION
                | op::LE_CREATE_CONNECTION
                | op::LE_CONNECTION_UPDATE
                | op::LE_READ_REMOTE_FEATURES
        );
        if p.len() != length {
            if with_status {
                self.command_status(opcode, status::INVALID_PARAMETERS);
            } else {
                self.complete(opcode, &[status::INVALID_PARAMETERS]);
            }
        } else if with_status {
            let (code, orders) = self.link_command(opcode, p);
            self.command_status(opcode, code);
            if let Some((index, orders)) = orders {
                self.obey(index, orders);
            }
        } else {
            let returned = match self.plain_command(opcode, p) {
                Ok(mut returned) => {
                    returned.insert(0, 0);
                    returned
                }
                Err((code, mut returned)) => {
                    returned.insert(0, code);
                    returned
                }
            };
            self.complete(opcode, &returned);
            if opcode == op::LE_CREATE_CONNECTION_CANCEL && returned[0] == 0 {
                self.connection_complete_error(status::UNKNOWN_CONNECTION);
            }
            if opcode == op::LE_SET_DATA_LENGTH && returned[0] == 0 {
                let handle = word(p, 0);
                if let Some(index) = self.links.iter().position(|l| l.handle == handle) {
                    let orders = self.links[index].set_data_length(word(p, 2));
                    self.obey(index, orders);
                }
            }
        }
    }

    /// Commands answered by Command Status.
    fn link_command(&mut self, opcode: u16, p: &[u8]) -> (u8, Orders) {
        if opcode == op::LE_CREATE_CONNECTION {
            return (self.create_connection(p), None);
        }
        let handle = word(p, 0);
        let Some(index) = self.links.iter().position(|l| l.handle == handle) else {
            return (status::UNKNOWN_CONNECTION, None);
        };
        let link = &mut self.links[index];
        match opcode {
            op::DISCONNECT => {
                if matches!(p[2], 0x05 | 0x13 | 0x14 | 0x15 | 0x1a | 0x29 | 0x3b) {
                    link.terminate(p[2]);
                    (0, None)
                } else {
                    (status::INVALID_PARAMETERS, None)
                }
            }
            op::READ_REMOTE_VERSION => (0, Some((index, link.ask_version()))),
            op::LE_READ_REMOTE_FEATURES => (0, Some((index, link.ask_features()))),
            _ => {
                let (low, high) = (word(p, 2), word(p, 4));
                let (latency, timeout) = (word(p, 6), word(p, 8));
                if !sound(low, high, latency, timeout) {
                    (status::INVALID_PARAMETERS, None)
                } else if link.role == Role::Peripheral {
                    (status::UNSUPPORTED_REMOTE_FEATURE, None)
                } else if link.update(high, latency, timeout) {
                    (0, None)
                } else {
                    (status::COMMAND_DISALLOWED, None)
                }
            }
        }
    }

    fn create_connection(&mut self, p: &[u8]) -> u8 {
        let (low, high) = (word(p, 13), word(p, 15));
        let (latency, timeout) = (word(p, 17), word(p, 19));
        let (interval, window) = (word(p, 0), word(p, 2));
        if !sound(low, high, latency, timeout)
            || !(4..=0x4000).contains(&interval)
            || !(4..=interval).contains(&window)
            || p[4] > 1
        {
            return status::INVALID_PARAMETERS;
        }
        if p[5] > 1 || p[12] > 1 {
            return status::UNSUPPORTED_FEATURE; // private addresses
        }
        if self.init.is_some() || self.links.len() >= MAX_LINKS {
            return status::COMMAND_DISALLOWED;
        }
        self.init = Some(Initiating {
            interval,
            window,
            peer: (p[4] == 0).then(|| address(p[5], &p[6..12])),
            own_random: p[12] == 1,
            link: LinkData {
                aa: 0,
                crc_init: [0x55; 3],
                win_size: 1,
                win_offset: 0,
                interval: high,
                latency,
                timeout,
                channels: [0xff, 0xff, 0xff, 0xff, 0x1f],
                hop: 5,
            },
        });
        0
    }

    /// Commands answered by Command Complete: the values after the status.
    fn plain_command(&mut self, opcode: u16, p: &[u8]) -> Result<Vec<u8>, (u8, Vec<u8>)> {
        let error = |code: u8| Err((code, Vec::new()));
        match opcode {
            op::RESET => {
                let unsupported = std::mem::take(&mut self.unsupported);
                let actions = std::mem::take(&mut self.actions);
                let now = self.now;
                let next_handle = self.next_handle;
                *self = Self {
                    unsupported,
                    actions,
                    now,
                    next_handle,
                    ..Self::new(self.public.bytes, self.rng)
                };
            }
            op::SET_EVENT_MASK => self.event_mask = mask(p),
            op::LE_SET_EVENT_MASK => self.le_mask = mask(p),
            op::READ_LOCAL_VERSION => {
                let mut out = vec![VERSION, 0, 0, VERSION];
                out.extend(COMPANY.to_le_bytes());
                out.extend([0, 0]);
                return Ok(out);
            }
            op::READ_LOCAL_COMMANDS => {
                let mut out = vec![0; 64];
                for (_, octet, bit) in op::BITS {
                    out[octet] |= 1 << bit;
                }
                return Ok(out);
            }
            // BR/EDR not supported, LE supported.
            op::READ_LOCAL_FEATURES => return Ok(vec![0, 0, 0, 0, 0x60, 0, 0, 0]),
            op::READ_BUFFER_SIZE => return Ok(vec![0; 7]),
            op::READ_BD_ADDR => return Ok(self.public.bytes.to_vec()),
            op::READ_RSSI => {
                let handle = word(p, 0);
                return match self.links.iter().find(|l| l.handle == handle) {
                    Some(link) => Ok(vec![p[0], p[1], rssi(link.rssi())]),
                    None => Err((status::UNKNOWN_CONNECTION, vec![p[0], p[1], 127])),
                };
            }
            op::LE_READ_BUFFER_SIZE => {
                let [low, high] = ACL_LENGTH.to_le_bytes();
                return Ok(vec![low, high, ACL_PACKETS]);
            }
            op::LE_READ_LOCAL_FEATURES => return Ok(FEATURES.to_le_bytes().to_vec()),
            op::LE_SET_RANDOM_ADDRESS => self.random = address(1, p),
            op::LE_SET_ADV_PARAMETERS => {
                if self.adv.enabled {
                    return error(status::COMMAND_DISALLOWED);
                }
                let (low, high) = (word(p, 0), word(p, 2));
                let fast = p[4] == 1;
                if p[4] > 4
                    || !fast && (!(0x20..=0x4000).contains(&low) || !(low..=0x4000).contains(&high))
                    || p[13] & 7 == 0
                    || p[14] > 3
                {
                    return error(status::INVALID_PARAMETERS);
                }
                if p[5] > 1 || p[6] > 1 {
                    return error(status::UNSUPPORTED_FEATURE); // private addresses
                }
                self.adv = Advertising {
                    interval: low,
                    kind: p[4],
                    own_random: p[5] == 1,
                    peer: address(p[6], &p[7..13]),
                    channels: p[13] & 7,
                    policy: p[14],
                    ..self.adv.clone()
                };
            }
            op::LE_READ_ADV_TX_POWER => return Ok(vec![0]),
            op::LE_SET_ADV_DATA | op::LE_SET_SCAN_RESPONSE => {
                let Some(data) = p[1..].get(..usize::from(p[0])) else {
                    return error(status::INVALID_PARAMETERS);
                };
                if opcode == op::LE_SET_ADV_DATA {
                    self.adv.data = data.to_vec();
                } else {
                    self.adv.response = data.to_vec();
                }
            }
            op::LE_SET_ADV_ENABLE => match p[0] {
                0 => self.adv.enabled = false,
                1 if self.adv.enabled => {}
                1 => {
                    self.adv.enabled = true;
                    self.adv.next = self.now;
                    self.adv.stop = (self.adv.kind == 1).then_some(self.now + 1_280 * MS);
                }
                _ => return error(status::INVALID_PARAMETERS),
            },
            op::LE_SET_SCAN_PARAMETERS => {
                if self.scan.enabled {
                    return error(status::COMMAND_DISALLOWED);
                }
                let (interval, window) = (word(p, 1), word(p, 3));
                if p[0] > 1
                    || !(4..=0x4000).contains(&interval)
                    || !(4..=interval).contains(&window)
                    || p[6] > 3
                {
                    return error(status::INVALID_PARAMETERS);
                }
                if p[5] > 1 {
                    return error(status::UNSUPPORTED_FEATURE); // private addresses
                }
                self.scan.active = p[0] == 1;
                self.scan.interval = interval;
                self.scan.window = window;
                self.scan.own_random = p[5] == 1;
                self.scan.policy = p[6];
            }
            op::LE_SET_SCAN_ENABLE => {
                if p[0] > 1 || p[1] > 1 {
                    return error(status::INVALID_PARAMETERS);
                }
                self.scan.enabled = p[0] == 1;
                self.scan.filter = p[1] == 1;
                self.scan.seen.clear();
                if !self.scan.enabled && matches!(self.activity, Activity::Request { .. }) {
                    self.activity = Activity::Idle;
                }
            }
            op::LE_CREATE_CONNECTION_CANCEL => {
                if self.init.take().is_none() {
                    return error(status::COMMAND_DISALLOWED);
                }
                if matches!(self.activity, Activity::Connect { .. }) {
                    self.activity = Activity::Idle;
                }
            }
            op::LE_READ_ACCEPT_LIST_SIZE => return Ok(vec![ACCEPT_LIST as u8]),
            op::LE_CLEAR_ACCEPT_LIST => self.accept.clear(),
            op::LE_ADD_ACCEPT_LIST => {
                let who = address(p[0], &p[1..7]);
                if !self.accept.contains(&who) {
                    if self.accept.len() >= ACCEPT_LIST {
                        return error(0x07); // memory capacity exceeded
                    }
                    self.accept.push(who);
                }
            }
            op::LE_REMOVE_ACCEPT_LIST => {
                let who = address(p[0], &p[1..7]);
                self.accept.retain(|a| *a != who);
            }
            op::LE_READ_CHANNEL_MAP => {
                let handle = word(p, 0);
                let known = self.links.iter().any(|l| l.handle == handle);
                let mut out = p.to_vec();
                out.extend([0xff, 0xff, 0xff, 0xff, 0x1f]);
                return if known {
                    Ok(out)
                } else {
                    Err((status::UNKNOWN_CONNECTION, out))
                };
            }
            op::LE_RAND => return Ok(self.random().to_le_bytes().to_vec()),
            op::LE_READ_STATES => return Ok(0x03ff_ffff_ffff_u64.to_le_bytes().to_vec()),
            op::LE_SET_DATA_LENGTH => {
                let handle = word(p, 0);
                let known = self.links.iter().any(|l| l.handle == handle);
                let code = if !known {
                    status::UNKNOWN_CONNECTION
                } else if !(27..=251).contains(&word(p, 2)) {
                    status::INVALID_PARAMETERS
                } else {
                    return Ok(p[..2].to_vec());
                };
                return Err((code, p[..2].to_vec()));
            }
            op::LE_READ_DEFAULT_DATA_LENGTH => {
                let mut out = self.default_octets.to_le_bytes().to_vec();
                out.extend(data_time(self.default_octets).to_le_bytes());
                return Ok(out);
            }
            op::LE_WRITE_DEFAULT_DATA_LENGTH => {
                let octets = word(p, 0);
                if !(27..=251).contains(&octets) {
                    return error(status::INVALID_PARAMETERS);
                }
                self.default_octets = octets;
            }
            op::LE_READ_RESOLVING_LIST_SIZE => return Ok(vec![ACCEPT_LIST as u8]),
            op::LE_READ_MAX_DATA_LENGTH => {
                let octets = u16::from(MAX_OCTETS);
                let mut out = Vec::new();
                for value in [octets, data_time(octets), octets, data_time(octets)] {
                    out.extend(value.to_le_bytes());
                }
                return Ok(out);
            }
            // Accepted without effect. Nobody here uses private addresses,
            // and NimBLE fills the resolving list at its start.
            _ => {}
        }
        Ok(Vec::new())
    }
}

/// Start of the next scan window or end of the current one after `now`.
const fn scan_edge(now: u64, interval: u64, window: u64) -> u64 {
    let start = now / interval * interval;
    if window < interval && now < start + window {
        start + window
    } else {
        start + interval
    }
}

/// Connection parameters in their ranges, timeout longer than the events
/// the peer may skip.
fn sound(low: u16, high: u16, latency: u16, timeout: u16) -> bool {
    (6..=3200).contains(&low)
        && (low..=3200).contains(&high)
        && latency <= 499
        && (10..=3200).contains(&timeout)
        && u32::from(timeout) * 4 > (1 + u32::from(latency)) * u32::from(high)
}

fn mask(p: &[u8]) -> u64 {
    let mut bytes = [0; 8];
    bytes.copy_from_slice(&p[..8]);
    u64::from_le_bytes(bytes)
}

/// Airtime in us of a data frame with `octets` payload and an integrity
/// check (4 bytes), as HCI counts it.
const fn data_time(octets: u16) -> u16 {
    (octets + 14) * 8
}
