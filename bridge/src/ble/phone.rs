// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Simulated phone `[[radio.ble_central]]`: a small host (GAP central, L2CAP,
//! ATT client) on the simulated controller that runs a script. Writes a log
//! of JSON lines. Docs: `docs/ble.md`.

use std::collections::{BTreeMap, VecDeque};

use super::controller::{H4_ACL, H4_COMMAND, H4_EVENT, status};
use super::pdu::{Address, MS};
use super::script::{Step, Uuid};
use crate::hex::hex;
use crate::json::json_string;

/// What the phone wants from its surroundings.
#[derive(Clone, Debug, PartialEq)]
pub enum Output {
    /// H4 packet for its controller.
    Packet(Vec<u8>),
    /// Fields of one log line after time and node.
    Log(String),
    /// The script ended with an error: code, text.
    Failed(&'static str, String),
    Move([f64; 3]),
}

/// ATT opcodes.
mod att {
    pub const ERROR: u8 = 0x01;
    pub const MTU_REQ: u8 = 0x02;
    pub const MTU_RSP: u8 = 0x03;
    pub const FIND_INFO_REQ: u8 = 0x04;
    pub const FIND_INFO_RSP: u8 = 0x05;
    pub const READ_BY_TYPE_REQ: u8 = 0x08;
    pub const READ_BY_TYPE_RSP: u8 = 0x09;
    pub const READ_REQ: u8 = 0x0a;
    pub const READ_RSP: u8 = 0x0b;
    pub const READ_BLOB_REQ: u8 = 0x0c;
    pub const READ_BLOB_RSP: u8 = 0x0d;
    pub const WRITE_REQ: u8 = 0x12;
    pub const WRITE_RSP: u8 = 0x13;
    pub const NOTIFY: u8 = 0x1b;
    pub const INDICATE: u8 = 0x1d;
    pub const CONFIRM: u8 = 0x1e;
    pub const WRITE_CMD: u8 = 0x52;

    pub const NOT_FOUND: u8 = 0x0a;
}

const CID_ATT: u16 = 4;
const CID_SIGNAL: u16 = 5;
const CID_SECURITY: u16 = 6;
/// ATT_MTU: an ATT packet fills one 251 byte link layer frame.
const MTU: u16 = 247;
/// An ATT request without answer ends the script after this.
const ATT_TIMEOUT: u64 = 30_000 * MS;
/// Connection parameters: 30 ms interval, 4 s supervision timeout.
const INTERVAL: u16 = 24;
const TIMEOUT: u16 = 400;

const PROPERTY_NOTIFY: u8 = 0x10;
const PROPERTY_INDICATE: u8 = 0x20;

#[derive(Clone, Debug)]
struct Characteristic {
    declaration: u16,
    value: u16,
    properties: u8,
    uuid: Uuid,
}

#[derive(Clone, Debug, PartialEq)]
enum State {
    /// Controller setup commands are running.
    Setup,
    /// The next step may start.
    Ready,
    Scanning,
    /// Scan for the device of a `connect` step.
    Searching(String),
    Connecting(String),
    Mtu,
    Discover,
    /// Reading the value so far.
    Reading(Vec<u8>),
    Writing,
    /// Search for the configuration descriptor, value to write there.
    Descriptor {
        next: u16,
        last: u16,
        value: u8,
    },
    Configuring,
    Notifications(u64),
    Disconnecting,
    WaitDisconnect,
    Waiting,
    Ended,
}

struct Connection {
    handle: u16,
    characteristics: Vec<Characteristic>,
    /// L2CAP packet so far.
    partial: Vec<u8>,
}

pub struct Phone {
    steps: VecDeque<Step>,
    step: Option<Step>,
    state: State,
    /// When the state gives up (or a wait is over).
    deadline: Option<u64>,
    /// Commands waiting for the answer to the one before.
    commands: VecDeque<Vec<u8>>,
    busy: bool,
    /// Names heard in this scan.
    heard: BTreeMap<Address, String>,
    connection: Option<Connection>,
    notifications: u64,
    mtu: u16,
    /// End of the time limit of the `connect` step.
    search_until: u64,
    /// Signal level of the last frame, if the surroundings tell it.
    rssi: Option<i8>,
    out: VecDeque<Output>,
    now: u64,
}

fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn seconds(value: f64) -> u64 {
    (value * 1e12).round() as u64
}

/// UUID as in the script: big endian hex.
fn uuid_text(uuid: &[u8]) -> String {
    hex(&uuid.iter().rev().copied().collect::<Vec<u8>>())
}

/// Same attribute type; 16 bit UUIDs stand for their 128 bit form.
fn same(a: &[u8], b: &[u8]) -> bool {
    fn long(uuid: &[u8]) -> Vec<u8> {
        let mut full = vec![
            0xfb, 0x34, 0x9b, 0x5f, 0x80, 0x00, 0x00, 0x80, 0x00, 0x10, 0, 0, 0, 0, 0, 0,
        ];
        if uuid.len() == 2 {
            full[12..14].copy_from_slice(uuid);
            full
        } else {
            uuid.to_vec()
        }
    }
    long(a) == long(b)
}

/// Device name in advertising data: complete, else shortened.
fn name(data: &[u8]) -> Option<String> {
    let mut short = None;
    let mut rest = data;
    while let [len, tail @ ..] = rest {
        if *len == 0 {
            break;
        }
        let field = tail.get(..usize::from(*len))?;
        match field[0] {
            0x09 => return Some(String::from_utf8_lossy(&field[1..]).into_owned()),
            0x08 => short = Some(String::from_utf8_lossy(&field[1..]).into_owned()),
            _ => {}
        }
        rest = &tail[usize::from(*len)..];
    }
    short
}

impl Phone {
    pub fn new(steps: Vec<Step>) -> Self {
        let mut phone = Self {
            steps: steps.into(),
            step: None,
            state: State::Setup,
            deadline: None,
            commands: VecDeque::new(),
            busy: false,
            heard: BTreeMap::new(),
            connection: None,
            notifications: 0,
            mtu: 23,
            search_until: 0,
            rssi: None,
            out: VecDeque::new(),
            now: 0,
        };
        phone.command(0x0c03, &[]); // Reset
        phone.command(0x0c01, &[0xff; 8]); // Set Event Mask
        // LE events: connection complete, advertising report, update,
        // remote features, data length.
        phone.command(0x2001, &[0x4f, 0, 0, 0, 0, 0, 0, 0]);
        phone.command(0x2024, &[251, 0, 0x48, 0x08]); // default data length
        // Active scan, 60 ms per channel without gaps.
        phone.command(0x200b, &[1, 96, 0, 96, 0, 0, 0]);
        phone
    }

    pub fn take_output(&mut self) -> Option<Output> {
        self.out.pop_front()
    }

    pub const fn next(&self) -> Option<u64> {
        self.deadline
    }

    pub fn set_rssi(&mut self, rssi: i8) {
        self.rssi = Some(rssi);
    }

    // ---------------------------------------------------------- helpers

    fn command(&mut self, opcode: u16, parameters: &[u8]) {
        let [low, high] = opcode.to_le_bytes();
        let mut packet = vec![H4_COMMAND, low, high, parameters.len() as u8];
        packet.extend(parameters);
        self.commands.push_back(packet);
        self.next_command();
    }

    fn next_command(&mut self) {
        if !self.busy
            && let Some(packet) = self.commands.pop_front()
        {
            self.busy = true;
            self.out.push_back(Output::Packet(packet));
        }
    }

    fn log(&mut self, event: &str, fields: &str) {
        self.out
            .push_back(Output::Log(format!("\"event\":\"{event}\"{fields}")));
    }

    fn fail(&mut self, code: &'static str, text: String) {
        self.log(
            "error",
            &format!(",\"code\":\"{code}\",\"text\":{}", json_string(&text)),
        );
        self.state = State::Ended;
        self.deadline = None;
        self.out.push_back(Output::Failed(code, text));
    }

    /// `EMU082` of the current step.
    fn step_failed(&mut self, reason: &str) {
        let what = match &self.step {
            Some(Step::Scan { .. }) => "scan".to_string(),
            Some(Step::Connect { name, .. }) => format!("connect to '{name}'"),
            Some(Step::Disconnect) => "disconnect".to_string(),
            Some(Step::Read { uuid }) => format!("read of {}", uuid_text(uuid)),
            Some(Step::Write { uuid, .. }) => format!("write to {}", uuid_text(uuid)),
            Some(Step::Subscribe { uuid }) => format!("subscribe to {}", uuid_text(uuid)),
            Some(Step::WaitNotify { .. }) => "wait for notifications".to_string(),
            Some(Step::WaitDisconnect { .. }) => "wait for disconnect".to_string(),
            Some(Step::Wait { .. }) => "wait".to_string(),
            Some(Step::Move { .. }) => "move".to_string(),
            None => "start".to_string(),
        };
        self.fail("EMU082", format!("ble {what} failed: {reason}"));
    }

    fn rssi_field(&self) -> String {
        self.rssi
            .map_or_else(String::new, |rssi| format!(",\"rssi\":{rssi}"))
    }

    fn wait(&mut self, state: State, until: Option<u64>) {
        self.state = state;
        self.deadline = until;
    }

    fn ready(&mut self) {
        self.step = None;
        self.wait(State::Ready, None);
    }

    // ------------------------------------------------------------- time

    pub fn tick(&mut self, now: u64) {
        self.now = now;
        if self.deadline.is_some_and(|deadline| deadline <= now) {
            self.deadline = None;
            self.timed_out();
        }
        self.run();
    }

    fn timed_out(&mut self) {
        match self.state.clone() {
            State::Scanning => {
                self.command(0x200c, &[0, 0]);
                self.ready();
            }
            State::Searching(name) | State::Connecting(name) => {
                if matches!(self.state, State::Searching(_)) {
                    self.command(0x200c, &[0, 0]);
                } else {
                    self.command(0x200e, &[]);
                }
                let limit = match &self.step {
                    Some(Step::Connect { seconds, .. }) => *seconds,
                    _ => 0.0,
                };
                self.fail(
                    "EMU080",
                    format!("ble device '{name}' not found within {limit} s"),
                );
            }
            State::Notifications(count) => {
                let came = self.notifications;
                self.step_failed(&format!("{came} of {count} within the time limit"));
            }
            State::WaitDisconnect => self.step_failed("still connected at the time limit"),
            State::Waiting => self.ready(),
            State::Setup | State::Ready | State::Ended => {}
            _ => self.step_failed("no answer within 30 s"),
        }
    }

    /// Starts steps until one has to wait.
    fn run(&mut self) {
        while self.state == State::Ready {
            let Some(step) = self.steps.pop_front() else {
                self.log("done", "");
                self.state = State::Ended;
                return;
            };
            self.step = Some(step.clone());
            self.start(step);
        }
    }

    fn start(&mut self, step: Step) {
        let needs_link = matches!(
            step,
            Step::Disconnect
                | Step::Read { .. }
                | Step::Write { .. }
                | Step::Subscribe { .. }
                | Step::WaitNotify { .. }
        );
        if needs_link && self.connection.is_none() {
            return self.step_failed("not connected");
        }
        match step {
            Step::Scan { seconds: limit } => {
                self.search(State::Scanning, self.now + seconds(limit));
            }
            Step::Connect {
                name,
                seconds: limit,
            } => {
                if self.connection.is_some() {
                    return self.step_failed("already connected");
                }
                self.search(State::Searching(name), self.now + seconds(limit));
            }
            Step::Disconnect => {
                if let Some(connection) = &self.connection {
                    let [low, high] = connection.handle.to_le_bytes();
                    self.command(0x0406, &[low, high, status::REMOTE_USER_TERMINATED]);
                }
                self.wait(State::Disconnecting, None);
            }
            Step::Read { uuid } => {
                if let Some(c) = self.find(&uuid) {
                    self.request(
                        State::Reading(Vec::new()),
                        att::READ_REQ,
                        &c.value.to_le_bytes(),
                    );
                }
            }
            Step::Write {
                uuid,
                value,
                response,
            } => {
                let Some(c) = self.find(&uuid) else { return };
                let mut body = c.value.to_le_bytes().to_vec();
                body.extend(&value);
                if response {
                    self.request(State::Writing, att::WRITE_REQ, &body);
                } else {
                    self.send_att(att::WRITE_CMD, &body);
                    self.written();
                }
            }
            Step::Subscribe { uuid } => self.subscribe(&uuid),
            Step::WaitNotify {
                count,
                seconds: limit,
            } => {
                self.wait(State::Notifications(count), Some(self.now + seconds(limit)));
                self.count_notifications();
            }
            Step::WaitDisconnect { seconds: limit } => {
                if self.connection.is_none() {
                    return self.ready();
                }
                self.wait(State::WaitDisconnect, Some(self.now + seconds(limit)));
            }
            Step::Wait { ms } => {
                self.wait(State::Waiting, Some(self.now + seconds(ms / 1000.0)));
            }
            Step::Move { position } => {
                self.out.push_back(Output::Move(position));
                let [x, y, z] = position;
                self.log("moved", &format!(",\"position\":[{x},{y},{z}]"));
                self.ready();
            }
        }
    }

    fn search(&mut self, state: State, until: u64) {
        self.heard.clear();
        self.search_until = until;
        self.wait(state, Some(until));
        self.command(0x200c, &[1, 0]);
    }

    /// Characteristic `uuid`; ends the script if the device has none.
    fn find(&mut self, uuid: &[u8]) -> Option<Characteristic> {
        let found = self
            .connection
            .as_ref()
            .and_then(|c| c.characteristics.iter().find(|c| same(&c.uuid, uuid)))
            .cloned();
        if found.is_none() {
            self.step_failed("no such characteristic");
        }
        found
    }

    fn subscribe(&mut self, uuid: &[u8]) {
        let Some(c) = self.find(uuid) else { return };
        let value = if c.properties & PROPERTY_NOTIFY != 0 {
            1
        } else if c.properties & PROPERTY_INDICATE != 0 {
            2
        } else {
            return self.step_failed("no notifications or indications");
        };
        // Descriptors end at the next declaration.
        let last = self
            .connection
            .iter()
            .flat_map(|connection| &connection.characteristics)
            .map(|other| other.declaration)
            .filter(|declaration| *declaration > c.value)
            .min()
            .map_or(0xffff, |declaration| declaration - 1);
        if c.value >= last {
            return self.step_failed("no configuration descriptor");
        }
        self.find_descriptor(c.value + 1, last, value);
    }

    fn find_descriptor(&mut self, next: u16, last: u16, value: u8) {
        let mut body = next.to_le_bytes().to_vec();
        body.extend(last.to_le_bytes());
        self.request(
            State::Descriptor { next, last, value },
            att::FIND_INFO_REQ,
            &body,
        );
    }

    fn written(&mut self) {
        if let Some(Step::Write { uuid, value, .. }) = &self.step {
            let fields = format!(
                ",\"char\":\"{}\",\"value\":\"{}\"",
                uuid_text(uuid),
                hex(value)
            );
            self.log("written", &fields);
        }
        self.ready();
    }

    fn count_notifications(&mut self) {
        if let State::Notifications(count) = self.state
            && self.notifications >= count
        {
            self.notifications = 0;
            self.ready();
        }
    }

    // ------------------------------------------------------------ L2CAP

    fn send(&mut self, channel: u16, payload: &[u8]) {
        let Some(connection) = &self.connection else {
            return;
        };
        let [low, high] = connection.handle.to_le_bytes();
        let mut packet = vec![H4_ACL, low, high];
        packet.extend((payload.len() as u16 + 4).to_le_bytes());
        packet.extend((payload.len() as u16).to_le_bytes());
        packet.extend(channel.to_le_bytes());
        packet.extend(payload);
        self.out.push_back(Output::Packet(packet));
    }

    fn send_att(&mut self, opcode: u8, body: &[u8]) {
        let mut payload = vec![opcode];
        payload.extend(body);
        self.send(CID_ATT, &payload);
    }

    fn request(&mut self, state: State, opcode: u8, body: &[u8]) {
        self.wait(state, Some(self.now + ATT_TIMEOUT));
        self.send_att(opcode, body);
    }

    // ---------------------------------------------------------- receive

    /// H4 packet of the controller.
    pub fn receive(&mut self, now: u64, packet: &[u8]) {
        self.now = now;
        match packet {
            [H4_EVENT, code, _, body @ ..] => self.event(*code, body),
            [H4_ACL, _, flags, _, _, data @ ..] => self.acl(*flags >> 4 & 3, data),
            _ => {}
        }
        self.run();
    }

    fn event(&mut self, code: u8, body: &[u8]) {
        match (code, body) {
            (0x0e, _) | (0x0f, _) => {
                self.busy = false;
                self.next_command();
                if self.state == State::Setup && !self.busy {
                    self.state = State::Ready;
                }
            }
            (0x05, [_, _, _, reason]) => self.disconnected(*reason),
            (0x3e, [0x01, code, low, high, ..]) => {
                if let State::Connecting(_) = self.state
                    && *code == 0
                {
                    self.connected(u16::from_le_bytes([*low, *high]));
                }
            }
            (0x3e, [0x02, 1, kind, random, report @ ..]) if report.len() >= 8 => {
                let mut bytes = [0; 6];
                bytes.copy_from_slice(&report[..6]);
                let who = Address {
                    random: random & 1 != 0,
                    bytes,
                };
                let (data, rssi) = (&report[7..report.len() - 1], report[report.len() - 1]);
                self.heard(*kind, who, data, rssi as i8);
            }
            _ => {}
        }
    }

    fn heard(&mut self, kind: u8, who: Address, data: &[u8], rssi: i8) {
        let Some(name) = name(data) else { return };
        let searched = matches!(&self.state, State::Searching(wanted) if *wanted == name);
        let scanning = self.state == State::Scanning;
        if !(searched || scanning) || self.heard.get(&who) == Some(&name) {
            return;
        }
        self.heard.insert(who, name.clone());
        let fields = format!(
            ",\"name\":{},\"address\":\"{who}\",\"rssi\":{rssi}",
            json_string(&name)
        );
        self.log("found", &fields);
        // Types 2 and 3 do not let anybody connect.
        if !searched || matches!(kind, 2 | 3) {
            return;
        }
        self.command(0x200c, &[0, 0]);
        let mut p = vec![96, 0, 96, 0, 0, u8::from(who.random)];
        p.extend(who.bytes);
        p.push(0);
        for value in [INTERVAL, INTERVAL, 0, TIMEOUT, 0, 0] {
            p.extend(value.to_le_bytes());
        }
        self.command(0x200d, &p);
        self.state = State::Connecting(name);
    }

    fn connected(&mut self, handle: u16) {
        self.connection = Some(Connection {
            handle,
            characteristics: Vec::new(),
            partial: Vec::new(),
        });
        self.notifications = 0;
        self.mtu = 23;
        self.log("connected", "");
        self.request(State::Mtu, att::MTU_REQ, &MTU.to_le_bytes());
    }

    fn disconnected(&mut self, reason: u8) {
        self.connection = None;
        self.log("disconnected", &format!(",\"reason\":{reason}"));
        // CONNECT_IND was not heard: search again, as phones do.
        if self.state == State::Mtu
            && reason == status::FAILED_TO_ESTABLISH
            && let Some(Step::Connect { name, .. }) = self.step.clone()
        {
            let until = self.search_until.max(self.now);
            return self.search(State::Searching(name), until);
        }
        match self.state {
            State::Disconnecting | State::WaitDisconnect => self.ready(),
            State::Mtu
            | State::Discover
            | State::Reading(_)
            | State::Writing
            | State::Descriptor { .. }
            | State::Configuring
            | State::Notifications(_) => {
                self.step_failed(&format!("connection lost, reason {reason}"));
            }
            _ => {}
        }
    }

    fn acl(&mut self, flags: u8, data: &[u8]) {
        let Some(connection) = &mut self.connection else {
            return;
        };
        if flags != 1 {
            connection.partial.clear();
        }
        connection.partial.extend(data);
        let whole = &connection.partial;
        if whole.len() < 4 || whole.len() < 4 + usize::from(word(whole, 0)) {
            return;
        }
        let packet = std::mem::take(&mut connection.partial);
        let payload = &packet[4..4 + usize::from(word(&packet, 0))];
        match word(&packet, 2) {
            CID_ATT => self.attribute(payload),
            CID_SIGNAL => self.signal(payload),
            // Pairing Failed: pairing not supported.
            CID_SECURITY if matches!(payload.first(), Some(0x01 | 0x0b)) => {
                self.send(CID_SECURITY, &[0x05, 0x05]);
            }
            _ => {}
        }
    }

    /// L2CAP signalling: connection parameter updates are granted.
    fn signal(&mut self, payload: &[u8]) {
        let [code, id, _, _, body @ ..] = payload else {
            return;
        };
        if *code == 0x12 && body.len() == 8 {
            self.send(CID_SIGNAL, &[0x13, *id, 2, 0, 0, 0]);
            if let Some(connection) = &self.connection {
                let mut p = connection.handle.to_le_bytes().to_vec();
                p.extend(body);
                p.extend([0; 4]);
                self.command(0x2013, &p);
            }
        } else if matches!(code, 0x02 | 0x04 | 0x06 | 0x08 | 0x0a | 0x14 | 0x17) {
            // Command Reject: not understood.
            self.send(CID_SIGNAL, &[0x01, *id, 2, 0, 0, 0]);
        }
    }

    // -------------------------------------------------------------- ATT

    fn attribute(&mut self, payload: &[u8]) {
        let Some((&opcode, body)) = payload.split_first() else {
            return;
        };
        match opcode {
            att::NOTIFY | att::INDICATE if body.len() >= 2 => {
                let handle = word(body, 0);
                let uuid = self
                    .connection
                    .iter()
                    .flat_map(|c| &c.characteristics)
                    .find(|c| c.value == handle)
                    .map(|c| uuid_text(&c.uuid))
                    .unwrap_or_default();
                let mut fields = format!(",\"char\":\"{uuid}\",\"value\":\"{}\"", hex(&body[2..]));
                fields.push_str(&self.rssi_field());
                if opcode == att::INDICATE {
                    self.send_att(att::CONFIRM, &[]);
                    self.log("indicate", &fields);
                } else {
                    self.log("notify", &fields);
                }
                self.notifications += 1;
                self.count_notifications();
            }
            att::MTU_REQ => self.send_att(att::MTU_RSP, &MTU.to_le_bytes()),
            // Requests are even (commands have bit 6): no attributes here.
            _ if opcode & 0x41 == 0 && opcode != att::CONFIRM => {
                self.send_att(att::ERROR, &[opcode, 0, 0, 0x06]);
            }
            _ => self.answer(opcode, body),
        }
    }

    fn answer(&mut self, opcode: u8, body: &[u8]) {
        let error = match (opcode, body) {
            (att::ERROR, [_, _, _, code]) => Some(*code),
            _ => None,
        };
        match (self.state.clone(), opcode) {
            // An error leaves the default MTU.
            (State::Mtu, att::MTU_RSP | att::ERROR) => {
                if let (None, [low, high]) = (error, body) {
                    self.mtu = u16::from_le_bytes([*low, *high]).clamp(23, MTU);
                }
                self.discover(1);
            }
            (State::Discover, att::READ_BY_TYPE_RSP) => self.discovered(body),
            (State::Discover, att::ERROR) if error == Some(att::NOT_FOUND) => self.ready(),
            (State::Reading(mut value), att::READ_RSP | att::READ_BLOB_RSP) => {
                value.extend(body);
                self.read_more(value, body.len());
            }
            // The value ends where the last part ended.
            (State::Reading(value), att::ERROR) if !value.is_empty() => self.read_more(value, 0),
            (State::Writing, att::WRITE_RSP) => self.written(),
            (State::Descriptor { last, value, .. }, att::FIND_INFO_RSP) => {
                self.descriptors(body, last, value);
            }
            (State::Descriptor { .. }, att::ERROR) if error == Some(att::NOT_FOUND) => {
                self.step_failed("no configuration descriptor");
            }
            (State::Configuring, att::WRITE_RSP) => {
                if let Some(Step::Subscribe { uuid }) = &self.step {
                    let fields = format!(",\"char\":\"{}\"", uuid_text(uuid));
                    self.log("subscribed", &fields);
                }
                self.ready();
            }
            (
                State::Discover
                | State::Reading(_)
                | State::Writing
                | State::Descriptor { .. }
                | State::Configuring,
                att::ERROR,
            ) => {
                let code = error.unwrap_or(0);
                self.step_failed(&format!("ATT error 0x{code:02x}"));
            }
            _ => {}
        }
    }

    /// Characteristic declarations from handle `from` on.
    fn discover(&mut self, from: u16) {
        let mut body = from.to_le_bytes().to_vec();
        body.extend([0xff, 0xff, 0x03, 0x28]);
        self.request(State::Discover, att::READ_BY_TYPE_REQ, &body);
    }

    fn discovered(&mut self, body: &[u8]) {
        let (Some(&len), Some(connection)) = (body.first(), &mut self.connection) else {
            return;
        };
        let mut last = 0;
        // Declaration handle, properties, value handle, UUID.
        for entry in body[1..].chunks_exact(usize::from(len).max(1)) {
            if entry.len() != 7 && entry.len() != 21 {
                break;
            }
            last = word(entry, 0);
            connection.characteristics.push(Characteristic {
                declaration: last,
                properties: entry[2],
                value: word(entry, 3),
                uuid: entry[5..].to_vec(),
            });
        }
        if last == 0 {
            self.step_failed("bad answer to the characteristic discovery");
        } else if last == 0xffff {
            self.ready();
        } else {
            self.discover(last + 1);
        }
    }

    /// A part of `part` bytes came; a full one may have a next.
    fn read_more(&mut self, value: Vec<u8>, part: usize) {
        let Some(Step::Read { uuid }) = self.step.clone() else {
            return;
        };
        if part == usize::from(self.mtu) - 1 && value.len() < 512 {
            let Some(c) = self.find(&uuid) else { return };
            let mut body = c.value.to_le_bytes().to_vec();
            body.extend((value.len() as u16).to_le_bytes());
            return self.request(State::Reading(value), att::READ_BLOB_REQ, &body);
        }
        let mut fields = format!(
            ",\"char\":\"{}\",\"value\":\"{}\"",
            uuid_text(&uuid),
            hex(&value)
        );
        fields.push_str(&self.rssi_field());
        self.log("read", &fields);
        self.ready();
    }

    fn descriptors(&mut self, body: &[u8], last: u16, value: u8) {
        let size = match body.first() {
            Some(1) => 4,
            Some(2) => 18,
            _ => return self.step_failed("bad answer to the descriptor search"),
        };
        let mut seen = 0;
        for entry in body[1..].chunks_exact(size) {
            seen = word(entry, 0);
            if entry[2..] == [0x02, 0x29] {
                let mut body = entry[..2].to_vec();
                body.extend([value, 0]);
                return self.request(State::Configuring, att::WRITE_REQ, &body);
            }
        }
        if seen == 0 || seen >= last {
            return self.step_failed("no configuration descriptor");
        }
        self.find_descriptor(seen + 1, last, value);
    }
}
