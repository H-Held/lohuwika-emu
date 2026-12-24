// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Bluetooth LE (emu#027) at library level: simulated phones and firmware
//! host stacks on the simulated controllers of one `World`. `Board` stands
//! for the firmware: raw HCI, a small GATT server.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::too_many_arguments,
    clippy::type_complexity
)]

use lohuwika_emu_bridge::ble::script;
use lohuwika_emu_bridge::radio::{
    AccessPoint, Channel, Interferer, InterfererKind, Node, RadioConfig, Wall,
};
use lohuwika_emu_bridge::wifi::World;
use lohuwika_emu_bridge::wifi::msg::{ApSettings, Command, Event};

const US: u64 = 1_000_000;
const MS: u64 = 1_000 * US;
const S: u64 = 1_000 * MS;

/// GATT server of the board: battery level 2a19 (handle 3, read), fff1
/// (handle 5, notify, descriptor 6), fff2 (handle 8, write).
const VALUE: u8 = 0x5a;

struct Board {
    id: &'static str,
    handle: Option<u16>,
    subscribed: bool,
    written: Vec<Vec<u8>>,
    /// Disconnect reasons.
    reasons: Vec<u8>,
    /// Every HCI event.
    events: Vec<Vec<u8>>,
    att: Vec<Vec<u8>>,
    /// L2CAP packet so far.
    partial: Vec<u8>,
}

impl Board {
    fn new(id: &'static str) -> Self {
        Self {
            id,
            handle: None,
            subscribed: false,
            written: Vec::new(),
            reasons: Vec::new(),
            events: Vec::new(),
            att: Vec::new(),
            partial: Vec::new(),
        }
    }

    fn open(&self, world: &mut World, last: u8) {
        let open = Command::BleOpen {
            address: [last, 0, 0, 0, 0, 0x24],
        };
        world.command(self.id, world.now(), &open.encode()).unwrap();
        self.hci(world, 0x0c03, &[]);
        self.hci(world, 0x0c01, &[0xff; 8]);
        self.hci(world, 0x2001, &[0xff, 0, 0, 0, 0, 0, 0, 0]);
    }

    fn packet(&self, world: &mut World, packet: Vec<u8>) {
        let bytes = Command::Hci(packet).encode();
        world.command(self.id, world.now(), &bytes).unwrap();
    }

    fn hci(&self, world: &mut World, opcode: u16, parameters: &[u8]) {
        let [low, high] = opcode.to_le_bytes();
        let mut packet = vec![1, low, high, parameters.len() as u8];
        packet.extend(parameters);
        self.packet(world, packet);
    }

    /// Connectable advertising every 100 ms as `name`.
    fn advertise(&self, world: &mut World, name: &str) {
        self.hci(
            world,
            0x2006,
            &[160, 0, 160, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 0],
        );
        let mut data = vec![0; 32];
        data[0] = name.len() as u8 + 2;
        data[1] = name.len() as u8 + 1;
        data[2] = 9;
        data[3..3 + name.len()].copy_from_slice(name.as_bytes());
        self.hci(world, 0x2008, &data);
        self.hci(world, 0x200a, &[1]);
    }

    fn att(&self, world: &mut World, body: &[u8]) {
        let Some(handle) = self.handle else { return };
        let [low, high] = handle.to_le_bytes();
        let len = body.len() as u8;
        let mut packet = vec![2, low, high, len + 4, 0, len, 0, 4, 0];
        packet.extend(body);
        self.packet(world, packet);
    }

    fn take(&mut self, world: &mut World, packet: &[u8]) {
        if packet[0] == 4 {
            self.events.push(packet[1..].to_vec());
            match packet[1..] {
                [0x3e, _, 1, 0, low, high, ..] => {
                    self.handle = Some(u16::from_le_bytes([low, high]));
                }
                [5, _, _, _, _, reason] => {
                    self.handle = None;
                    self.subscribed = false;
                    self.reasons.push(reason);
                }
                _ => {}
            }
            return;
        }
        if packet[2] >> 4 & 3 != 1 {
            self.partial.clear();
        }
        self.partial.extend(&packet[5..]);
        if self.partial.len() < 4 + usize::from(self.partial[0]) {
            return;
        }
        let att = self.partial[4..].to_vec();
        self.att.push(att.clone());
        match att[..] {
            [2, ..] => self.att(world, &[3, 247, 0]),
            // Characteristics; none after handle 7.
            [8, from, ..] if from <= 2 => self.att(
                world,
                &[
                    9, 7, 2, 0, 0x02, 3, 0, 0x19, 0x2a, 4, 0, 0x10, 5, 0, 0xf1, 0xff, 7, 0, 0x08,
                    8, 0, 0xf2, 0xff,
                ],
            ),
            [8, from, high, ..] => self.att(world, &[1, 8, from, high, 0x0a]),
            [4, 6, ..] => self.att(world, &[5, 1, 6, 0, 0x02, 0x29]),
            [10, 3, 0] => self.att(world, &[11, VALUE]),
            [10, low, high] => self.att(world, &[1, 10, low, high, 0x02]),
            [0x12, 6, 0, on, 0] => {
                self.subscribed = on == 1;
                self.att(world, &[0x13]);
            }
            [0x12, 8, 0, ref value @ ..] => {
                self.written.push(value.to_vec());
                self.att(world, &[0x13]);
            }
            _ => {}
        }
    }
}

/// Runs to `end`; every subscribed board notifies a counter every 100 ms.
fn run(world: &mut World, boards: &mut [Board], end: u64) {
    let mut counter = 0;
    let mut notify = world.now() + 100 * MS;
    while world.now() < end {
        let next = world.next_event().unwrap_or(end).min(end).min(notify);
        world.run_until(next.max(world.now())).unwrap();
        for output in world.take_events() {
            let Event::Hci(packet) = output.event else {
                panic!("{output:?}");
            };
            let board = boards.iter_mut().find(|b| b.id == output.node).unwrap();
            board.take(world, &packet);
        }
        if world.now() >= notify {
            notify += 100 * MS;
            counter += 1;
            for board in boards.iter().filter(|b| b.subscribed) {
                board.att(world, &[0x1b, 5, 0, counter]);
            }
        }
    }
}

fn world_with(config: RadioConfig, distance: f64, text: &str) -> World {
    let mut phone = Node::new("phone", [distance, 0.0, 0.0]);
    phone.tx_power_dbm = 8.0;
    let steps = script::parse(text).unwrap();
    World::with_phones(config, Vec::new(), vec![(phone, steps)], &["board"]).unwrap()
}

fn config() -> RadioConfig {
    RadioConfig {
        nodes: vec![Node::new("board", [0.0; 3])],
        ..RadioConfig::default()
    }
}

fn lines(world: &mut World) -> Vec<String> {
    let log = world.take_ble_log();
    assert!(log.iter().all(|(node, _)| node == "phone"));
    log.into_iter().map(|(_, line)| line).collect()
}

fn of(lines: &[String], event: &str) -> Vec<String> {
    let key = format!("\"event\":\"{event}\"");
    lines.iter().filter(|l| l.contains(&key)).cloned().collect()
}

fn field<'a>(line: &'a str, key: &str) -> &'a str {
    let key = format!("\"{key}\":");
    let rest = &line[line.find(&key).unwrap() + key.len()..];
    rest.split([',', '}']).next().unwrap().trim_matches('"')
}

const ALL: &str = r#"{"op":"connect","name":"sensor","timeout_s":10}
{"op":"read","char":"2a19"}
{"op":"write","char":"fff2","value":"2a07"}
{"op":"subscribe","char":"fff1"}
{"op":"wait_notify","count":10}
{"op":"disconnect"}
"#;

#[test]
fn phone_reads_writes_and_gets_ten_notifications() {
    let mut world = world_with(config(), 3.0, ALL);
    let mut boards = [Board::new("board")];
    boards[0].open(&mut world, 1);
    boards[0].advertise(&mut world, "sensor");
    run(&mut world, &mut boards, 4 * S);
    let log = lines(&mut world);
    assert_eq!(world.take_warnings(), []);
    assert_eq!(of(&log, "done").len(), 1, "{log:#?}");
    let found = of(&log, "found");
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("\"address\":\"24:00:00:00:00:01\""));
    assert_eq!(field(&of(&log, "read")[0], "value"), "5a");
    let values: Vec<u8> = of(&log, "notify")
        .iter()
        .map(|l| u8::from_str_radix(field(l, "value"), 16).unwrap())
        .collect();
    assert!(values.len() >= 10, "{values:?}");
    assert!(values.windows(2).all(|w| w[1] == w[0] + 1), "{values:?}");
    assert_eq!(boards[0].written, [vec![0x2a, 7]]);
    // Remote User Terminated Connection; 0x16 at the side that ended it.
    assert_eq!(boards[0].reasons, [0x13]);
    assert_eq!(field(&of(&log, "disconnected")[0], "reason"), "22");
}

#[test]
fn unknown_device_and_silent_board_end_the_script_with_emu080() {
    for (advertised, wanted) in [(true, "nope"), (false, "sensor")] {
        let text = format!(r#"{{"op":"connect","name":"{wanted}","timeout_s":10}}"#);
        let mut world = world_with(config(), 3.0, &text);
        let mut boards = [Board::new("board")];
        boards[0].open(&mut world, 1);
        if advertised {
            boards[0].advertise(&mut world, "sensor");
        }
        run(&mut world, &mut boards, 10 * S - MS);
        assert_eq!(world.take_warnings(), []);
        run(&mut world, &mut boards, 10 * S + MS);
        let text = format!("ble device '{wanted}' not found within 10 s");
        assert_eq!(world.take_warnings(), [("EMU080", text.clone())]);
        let log = lines(&mut world);
        assert_eq!(log.len(), 1);
        assert!(log[0].contains(&format!("\"code\":\"EMU080\",\"text\":\"{text}\"")));
    }
}

#[test]
fn moving_out_of_range_ends_the_link_by_supervision_timeout() {
    let text = r#"{"op":"connect","name":"sensor"}
{"op":"move","position":[5000,0,0]}
{"op":"wait_disconnect"}
"#;
    let mut world = world_with(config(), 3.0, text);
    let mut boards = [Board::new("board")];
    boards[0].open(&mut world, 1);
    boards[0].advertise(&mut world, "sensor");
    run(&mut world, &mut boards, 8 * S);
    let log = lines(&mut world);
    // 0x08 Connection Timeout on both sides, 4 s after the last frame.
    assert_eq!(boards[0].reasons, [8], "{log:#?}");
    let lost = of(&log, "disconnected");
    assert_eq!(field(&lost[0], "reason"), "8");
    let moved: u64 = field(&of(&log, "moved")[0], "t").parse().unwrap();
    let lost: u64 = field(&lost[0], "t").parse().unwrap();
    assert!((3_900 * MS..=4_000 * MS).contains(&(lost - moved)));
    assert_eq!(of(&log, "done").len(), 1);
}

#[test]
fn interference_ends_the_link_too() {
    let quiet = config();
    let mut loud = config();
    loud.interferers.push(Interferer {
        position: [1.0, 0.0, 0.0],
        power_dbm: 30.0,
        kind: InterfererKind::Microwave {
            mains_hz: 50,
            sweep_mhz: (2400.0, 2480.0),
        },
    });
    // The oven is on half of the time: frames are lost, the link holds.
    for (config, all_ok) in [(quiet, true), (loud, false)] {
        let mut world = world_with(config, 3.0, ALL);
        let mut boards = [Board::new("board")];
        let trace = Trace::default();
        world.set_trace(Box::new(trace.clone()));
        boards[0].open(&mut world, 1);
        boards[0].advertise(&mut world, "sensor");
        run(&mut world, &mut boards, 8 * S);
        let log = lines(&mut world);
        assert_eq!(of(&log, "done").len(), 1, "{log:#?}");
        let text = String::from_utf8(trace.0.lock().unwrap().clone()).unwrap();
        assert_eq!(!text.contains("\"result\":\"interference\""), all_ok);
        // Lost frames come again: no value is missing or comes twice.
        let values: Vec<u8> = of(&log, "notify")
            .iter()
            .map(|l| u8::from_str_radix(field(l, "value"), 16).unwrap())
            .collect();
        assert!(values.windows(2).all(|w| w[1] == w[0] + 1), "{values:?}");
    }
}

#[derive(Clone, Default)]
struct Trace(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Trace {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_wall_lowers_the_rssi_by_its_loss() {
    let mut levels = Vec::new();
    for loss in [0.0, 10.0] {
        let mut config = config();
        if loss > 0.0 {
            config.walls.push(Wall {
                from: [1.0, -5.0],
                to: [1.0, 5.0],
                loss_db: loss,
            });
        }
        let mut world = world_with(config, 3.0, ALL);
        let mut boards = [Board::new("board")];
        boards[0].open(&mut world, 1);
        boards[0].advertise(&mut world, "sensor");
        run(&mut world, &mut boards, 4 * S);
        let log = lines(&mut world);
        let rssi = |event: &str| -> i32 { field(&of(&log, event)[0], "rssi").parse().unwrap() };
        levels.push([rssi("found"), rssi("notify")]);
    }
    for (without, with) in levels[0].iter().zip(levels[1]) {
        assert!((9..=11).contains(&(without - with)), "{levels:?}");
    }
}

#[test]
fn unsupported_and_broken_commands_get_their_status() {
    let mut world = world_with(config(), 3.0, "");
    let mut boards = [Board::new("board")];
    boards[0].open(&mut world, 1);
    run(&mut world, &mut boards, MS);
    boards[0].events.clear();
    // LE Set Extended Advertising Parameters (twice), LE Set Scan Enable
    // without parameters, Disconnect of no connection, then a good one.
    boards[0].hci(&mut world, 0x2036, &[0; 25]);
    boards[0].hci(&mut world, 0x2036, &[0; 25]);
    boards[0].hci(&mut world, 0x200c, &[]);
    boards[0].hci(&mut world, 0x0406, &[1, 0, 0x13]);
    boards[0].hci(&mut world, 0x1009, &[]);
    boards[0].packet(&mut world, vec![9, 9, 9]);
    run(&mut world, &mut boards, 2 * MS);
    assert_eq!(
        boards[0].events,
        [
            vec![0x0f, 4, 0x01, 1, 0x36, 0x20],
            vec![0x0f, 4, 0x01, 1, 0x36, 0x20],
            vec![0x0e, 4, 1, 0x0c, 0x20, 0x12],
            vec![0x0f, 4, 0x02, 1, 0x06, 0x04],
            vec![0x0e, 10, 1, 0x09, 0x10, 0, 1, 0, 0, 0, 0, 0x24],
        ]
    );
    assert_eq!(
        world.take_warnings(),
        [
            (
                "EMU083",
                "ble HCI command 0x2036 of 'board' not supported, answered with 'unknown command'"
                    .to_string()
            ),
            (
                "EMU071",
                "wifi message from 'board' not understood: b0090909".to_string()
            ),
        ]
    );
}

#[test]
fn script_steps_that_cannot_work_end_the_script_with_emu082() {
    let connect = r#"{"op":"connect","name":"sensor"}"#;
    let cases = [
        (
            r#"{"op":"read","char":"2a19"}"#.to_string(),
            "ble read of 2a19 failed: not connected",
        ),
        (
            format!("{connect}\n{{\"op\":\"read\",\"char\":\"abcd\"}}"),
            "ble read of abcd failed: no such characteristic",
        ),
        (
            format!("{connect}\n{{\"op\":\"read\",\"char\":\"fff1\"}}"),
            "ble read of fff1 failed: ATT error 0x02",
        ),
        (
            format!("{connect}\n{{\"op\":\"subscribe\",\"char\":\"2a19\"}}"),
            "ble subscribe to 2a19 failed: no notifications or indications",
        ),
        (
            format!("{connect}\n{{\"op\":\"wait_notify\",\"count\":3,\"timeout_s\":1}}"),
            "ble wait for notifications failed: 0 of 3 within the time limit",
        ),
    ];
    for (text, expected) in cases {
        let mut world = world_with(config(), 3.0, &text);
        let mut boards = [Board::new("board")];
        boards[0].open(&mut world, 1);
        boards[0].advertise(&mut world, "sensor");
        run(&mut world, &mut boards, 5 * S);
        assert_eq!(
            world.take_warnings(),
            [("EMU082", expected.to_string())],
            "{text}"
        );
        assert_eq!(of(&lines(&mut world), "done").len(), 0);
    }
}

/// Two firmware nodes: scan, connection, data both ways, new connection
/// parameters, remote version and features.
#[test]
fn two_boards_connect_to_each_other() {
    let config = RadioConfig {
        nodes: vec![
            Node::new("board", [0.0; 3]),
            Node::new("central", [2.0, 0.0, 0.0]),
        ],
        ..RadioConfig::default()
    };
    let mut world = World::new(config, Vec::new(), &["board", "central"]).unwrap();
    let mut boards = [Board::new("board"), Board::new("central")];
    boards[0].open(&mut world, 1);
    boards[0].advertise(&mut world, "sensor");
    boards[1].open(&mut world, 2);
    // Active scan, 50 ms window of 100 ms, no duplicates.
    boards[1].hci(&mut world, 0x200b, &[1, 160, 0, 80, 0, 0, 0]);
    boards[1].hci(&mut world, 0x200c, &[1, 1]);
    run(&mut world, &mut boards, S);
    let reports: Vec<u8> = boards[1]
        .events
        .iter()
        .filter(|e| e[0] == 0x3e && e[2] == 2)
        .map(|e| e[4])
        .collect();
    assert_eq!(reports, [0, 4], "ADV_IND and SCAN_RSP, once each");
    boards[1].hci(&mut world, 0x200c, &[0, 0]);
    let mut p = vec![160, 0, 160, 0, 0, 0, 1, 0, 0, 0, 0, 0x24, 0];
    p.extend([24, 0, 40, 0, 0, 0, 100, 0, 0, 0, 0, 0]);
    boards[1].hci(&mut world, 0x200d, &p);
    run(&mut world, &mut boards, 2 * S);
    assert!(boards.iter().all(|b| b.handle.is_some()));
    // ATT request and answer; a 200 byte packet goes in fragments.
    boards[1].att(&mut world, &[10, 3, 0]);
    let long: Vec<u8> = (0..200).collect();
    boards[1].att(&mut world, &[&[0x12, 8, 0][..], &long].concat());
    let [low, high] = boards[1].handle.unwrap().to_le_bytes();
    boards[1].hci(&mut world, 0x041d, &[low, high]);
    boards[1].hci(&mut world, 0x2016, &[low, high]);
    // 100 ms interval.
    boards[1].hci(
        &mut world,
        0x2013,
        &[low, high, 80, 0, 80, 0, 0, 0, 200, 0, 0, 0, 0, 0],
    );
    run(&mut world, &mut boards, 4 * S);
    assert_eq!(boards[1].att, [vec![11, VALUE], vec![0x13]]);
    assert_eq!(boards[0].written, [long]);
    let updated = [0x3e, 10, 3, 0, low, high, 80, 0, 0, 0, 200, 0];
    let has = |board: &Board, event: &[u8]| board.events.iter().any(|e| e == event);
    assert!(has(&boards[1], &updated));
    assert!(boards[0].events.iter().any(|e| e[..4] == updated[..4]));
    assert!(has(
        &boards[1],
        &[0x0c, 8, 0, low, high, 8, 0xff, 0xff, 0, 0]
    ));
    assert!(has(
        &boards[1],
        &[0x3e, 12, 4, 0, low, high, 0x38, 0, 0, 0, 0, 0, 0, 0]
    ));
    // Both host packets are acknowledged.
    let completed = boards[1].events.iter().filter(|e| e[0] == 0x13).count();
    assert_eq!(completed, 2);
    // The peripheral ends the link.
    let [low, high] = boards[0].handle.unwrap().to_le_bytes();
    boards[0].hci(&mut world, 0x0406, &[low, high, 0x13]);
    run(&mut world, &mut boards, 5 * S);
    assert_eq!(boards[0].reasons, [0x16]);
    assert_eq!(boards[1].reasons, [0x13]);
}

#[test]
fn power_off_silences_the_board_and_runs_repeat() {
    let run_once = |off: bool| {
        let mut world = world_with(config(), 3.0, r#"{"op":"connect","name":"sensor"}"#);
        let mut boards = [Board::new("board")];
        boards[0].open(&mut world, 1);
        boards[0].advertise(&mut world, "sensor");
        if off {
            world.power_off("board", world.now()).unwrap();
        }
        run(&mut world, &mut boards, 11 * S);
        lines(&mut world)
    };
    let first = run_once(false);
    assert_eq!(of(&first, "connected").len(), 1);
    assert_eq!(first, run_once(false));
    let off = run_once(true);
    assert_eq!(
        (of(&off, "connected").len(), of(&off, "error").len()),
        (0, 1)
    );
}

/// Wi-Fi and Bluetooth LE of one chip share the radio: the station joins
/// and stays connected while the phone gets its notifications.
#[test]
fn wifi_and_ble_run_on_one_chip() {
    let mut phone = Node::new("phone", [3.0, 0.0, 0.0]);
    phone.tx_power_dbm = 8.0;
    let mut ap = AccessPoint::new("ap", "lab", Channel::wifi(6).unwrap());
    ap.position = [0.0, 4.0, 0.0];
    let steps = script::parse(ALL).unwrap();
    let mut world =
        World::with_phones(config(), vec![ap], vec![(phone, steps)], &["board"]).unwrap();
    let mut board = Board::new("board");
    board.open(&mut world, 1);
    board.advertise(&mut world, "sensor");
    let start = Command::Start {
        mode: 1,
        sta_mac: [0x24, 0, 0, 0, 0, 1],
        ap_mac: [0x24, 0, 0, 0, 0, 2],
        ap: ApSettings::default(),
    };
    let connect = Command::Connect {
        ssid: b"lab".to_vec(),
        password: Vec::new(),
        bssid: None,
        channel: 0,
    };
    for command in [start, connect] {
        world
            .command("board", world.now(), &command.encode())
            .unwrap();
    }
    let (mut joined, mut lost, mut counter) = (0, 0, 0);
    let mut notify = 100 * MS;
    while world.now() < 10 * S {
        let next = world.next_event().unwrap_or(notify).min(notify);
        world.run_until(next.max(world.now())).unwrap();
        for output in world.take_events() {
            match output.event {
                Event::Hci(packet) => board.take(&mut world, &packet),
                Event::StaConnected { .. } => joined += 1,
                Event::StaDisconnected { .. } => lost += 1,
                _ => {}
            }
        }
        if world.now() >= notify {
            notify += 100 * MS;
            counter += 1;
            if board.subscribed {
                board.att(&mut world, &[0x1b, 5, 0, counter]);
            }
        }
    }
    let log = lines(&mut world);
    assert_eq!((joined, lost), (1, 0));
    assert_eq!(of(&log, "done").len(), 1, "{log:#?}");
    assert!(of(&log, "notify").len() >= 10);
}

#[test]
fn radio_states_follow_advertising() {
    let mut world = world_with(config(), 3.0, "");
    let board = Board::new("board");
    board.open(&mut world, 1);
    board.advertise(&mut world, "sensor");
    world.run_until(50 * MS).unwrap();
    let states: Vec<_> = world
        .take_radio_states()
        .into_iter()
        .map(|s| (s.time_ps, s.state))
        .collect();
    // ADV_IND with 14 bytes payload: 24 bytes, 192 us; then the radio
    // listens 150 us, CONNECT_IND (352 us) and 10 us. Three channels.
    let us = 1_000_000;
    let mut expected = Vec::new();
    for k in 0..3 {
        expected.push((k * 704 * us, "tx"));
        expected.push((k * 704 * us + 192 * us, "rx"));
    }
    expected.push((3 * 704 * us, "off"));
    assert_eq!(states, expected);
    // Negative: advertising off, no more states.
    board.hci(&mut world, 0x200a, &[0]);
    world.run_until(S).unwrap();
    assert_eq!(world.take_radio_states(), []);
}

// ------------------------------------------------------- EN low (emu#077)

/// A board in its first advertising frame, the trace, the radio states so far.
/// The phone does nothing: it is the receiver that puts the frames in the trace.
fn advertising_board() -> (World, Trace, Vec<(u64, &'static str)>) {
    let mut world = world_with(config(), 3.0, "");
    let trace = Trace::default();
    world.set_trace(Box::new(trace.clone()));
    let mut boards = [Board::new("board")];
    boards[0].open(&mut world, 1);
    boards[0].advertise(&mut world, "sensor");
    run(&mut world, &mut boards, 50 * US);
    let states = radio(&mut world);
    (world, trace, states)
}

fn radio(world: &mut World) -> Vec<(u64, &'static str)> {
    let states = world.take_radio_states();
    states.iter().map(|s| (s.time_ps, s.state)).collect()
}

/// Frames in the trace after `ms` more.
fn frames_after(world: &mut World, trace: &Trace, ms: u64) -> usize {
    world.run_until(world.now() + ms * MS).unwrap();
    let text = String::from_utf8(trace.0.lock().unwrap().clone()).unwrap();
    text.lines().count()
}

#[test]
fn power_off_during_a_frame_turns_the_radio_off_at_once() {
    // C1: the frame is on the air until long after `t`.
    let (mut world, trace, states) = advertising_board();
    let t = world.now();
    assert_eq!(t, 50 * US);
    assert_eq!(states.last().map(|s| s.1), Some("tx"), "{states:?}");
    world.power_off("board", t).unwrap();
    assert_eq!(radio(&mut world), [(t, "off")]);
    // C2: only this frame was ever sent, no state after `off`.
    assert_eq!(frames_after(&mut world, &trace, 500), 1);
    assert_eq!(radio(&mut world), []);
}

#[test]
fn power_off_between_frames_sends_nothing_more() {
    // C3. The first event: one frame on each of the three channels.
    let (mut world, trace, _) = advertising_board();
    let sent = frames_after(&mut world, &trace, 50);
    assert_eq!(sent, 3);
    assert_ne!(radio(&mut world).last().map(|s| s.1), Some("tx"));
    let t = world.now();
    world.power_off("board", t).unwrap();
    assert!(radio(&mut world).iter().all(|s| *s == (t, "off")));
    assert_eq!(frames_after(&mut world, &trace, 500), sent);
    assert_eq!(radio(&mut world), []);
}
