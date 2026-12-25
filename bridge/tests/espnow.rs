// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! ESP-NOW on the radio medium (emu#026): acknowledge, loss, range,
//! broadcast, channels, keys. Pure simulation, no QEMU.

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::panic)]

use lohuwika_emu_bridge::radio::{Node, RadioConfig};
use lohuwika_emu_bridge::wifi::World;
use lohuwika_emu_bridge::wifi::msg::{ApSettings, Command, Event, Iface};

const MS: u64 = 1_000_000_000;
const ALL: [u8; 6] = [0xff; 6];

/// Station address of node `k`; its access point address is one higher.
fn mac(k: u8) -> [u8; 6] {
    [0x24, 0, 0, 0, 0, 4 * k]
}

fn ap_mac(k: u8) -> [u8; 6] {
    [0x24, 0, 0, 0, 0, 4 * k + 1]
}

/// Started stations `n0`, `n1`, ... at these x positions in m.
fn world(places: &[f64], loss_rate: f64) -> World {
    let nodes: Vec<Node> = places
        .iter()
        .enumerate()
        .map(|(k, x)| Node::new(&format!("n{k}"), [*x, 0.0, 1.0]))
        .collect();
    let ids: Vec<String> = nodes.iter().map(|n| n.id.clone()).collect();
    let config = RadioConfig {
        nodes,
        loss_rate,
        seed: 3,
        ..RadioConfig::default()
    };
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mut world = World::new(config, Vec::new(), &ids).unwrap();
    for k in 0..ids.len() {
        start(&mut world, k as u8, 1);
    }
    world
}

fn start(world: &mut World, k: u8, mode: u8) {
    let command = Command::Start {
        mode,
        sta_mac: mac(k),
        ap_mac: ap_mac(k),
        ap: ApSettings {
            ssid: b"n".to_vec(),
            channel: 1,
            ..ApSettings::default()
        },
    };
    tell(world, k, &command);
}

fn tell(world: &mut World, k: u8, command: &Command) {
    let now = world.now();
    world
        .command(&format!("n{k}"), now, &command.encode())
        .unwrap();
}

fn send(world: &mut World, from: u8, dst: [u8; 6], data: &[u8]) {
    let command = Command::NowSend {
        iface: Iface::Sta,
        dst,
        key: None,
        data: data.to_vec(),
    };
    tell(world, from, &command);
}

/// Events of the next `ms`: (time, node, event).
fn run(world: &mut World, ms: u64) -> Vec<(u64, String, Event)> {
    world.run_until(world.now() + ms * MS).unwrap();
    let events = world.take_events();
    assert_eq!(world.take_warnings(), []);
    events
        .into_iter()
        .map(|o| (o.time_ps, o.node, o.event))
        .collect()
}

fn received(events: &[(u64, String, Event)], node: &str) -> Vec<Vec<u8>> {
    events
        .iter()
        .filter_map(|(_, n, event)| match event {
            Event::NowRx { data, .. } if n == node => Some(data.clone()),
            _ => None,
        })
        .collect()
}

fn status(events: &[(u64, String, Event)]) -> Vec<u8> {
    events
        .iter()
        .filter_map(|(_, _, event)| match event {
            Event::NowSent { status, .. } => Some(*status),
            _ => None,
        })
        .collect()
}

#[test]
fn unicast_is_received_and_acknowledged() {
    let mut world = world(&[0.0, 10.0], 0.0);
    send(&mut world, 0, mac(1), &[7; 250]);
    let events = run(&mut world, 20);
    let [(t_rx, n1, rx), (t_sent, n0, sent)] = events.as_slice() else {
        panic!("{events:?}");
    };
    assert_eq!((n1.as_str(), n0.as_str()), ("n1", "n0"));
    let Event::NowRx {
        src,
        dst,
        rssi,
        channel,
        key,
        data,
    } = rx
    else {
        panic!("{rx:?}");
    };
    assert_eq!((*src, *dst, *channel, *key), (mac(0), mac(1), 1, None));
    assert_eq!(data, &vec![7; 250]);
    // 20 dBm less the free space loss at 10 m, 2412 MHz (60.1 dB).
    assert_eq!(*rssi, -40);
    // 43 bytes around the data at 1 Mbit/s: 192 us + 293 * 8 us, after DIFS
    // (28 us) and 0 to 15 slots of 9 us. ACK: 10 us + 304 us.
    let air = 192 + 293 * 8;
    let us = t_rx / 1_000_000;
    assert!((air + 28..=air + 28 + 135).contains(&us), "{us}");
    // The medium rounds airtimes up by some ps.
    assert_eq!((t_sent - t_rx) / 1_000_000, 314);
    let wanted = Event::NowSent {
        iface: Iface::Sta,
        dst: mac(1),
        status: 0,
    };
    assert_eq!(*sent, wanted);
}

#[test]
fn unicast_out_of_range_fails() {
    let mut world = world(&[0.0, 100_000.0], 0.0);
    send(&mut world, 0, mac(1), b"x");
    let events = run(&mut world, 200);
    assert_eq!(status(&events), [1]);
    assert_eq!(events.len(), 1, "{events:?}");
}

#[test]
fn broadcast_reaches_the_nodes_in_range_only() {
    let mut world = world(&[0.0, 10.0, 20.0, 100_000.0], 0.0);
    send(&mut world, 0, ALL, b"all");
    let events = run(&mut world, 20);
    assert_eq!(received(&events, "n1"), [b"all"]);
    assert_eq!(received(&events, "n2"), [b"all"]);
    assert_eq!(received(&events, "n3"), Vec::<Vec<u8>>::new());
    assert_eq!(received(&events, "n0"), Vec::<Vec<u8>>::new());
    assert_eq!(status(&events), [0]);
}

/// R2: the status follows the medium. Lost frames are sent again; nothing
/// arrives twice, and success means received.
#[test]
fn status_follows_random_loss() {
    let mut world = world(&[0.0, 10.0], 0.6);
    let (mut good, mut failed) = (0, 0);
    for k in 0..100 {
        send(&mut world, 0, mac(1), &[k]);
        let events = run(&mut world, 200);
        let got = received(&events, "n1");
        assert!(got.len() <= 1, "twice: {events:?}");
        match status(&events).as_slice() {
            [0] => {
                assert_eq!(got, [[k]]);
                good += 1;
            }
            [1] => failed += 1,
            other => panic!("{other:?}"),
        }
    }
    // 7 tries, each good with 0.4 * 0.4: 1 - 0.84^7 = 70 %.
    assert!((55..=85).contains(&good), "{good}");
    assert_eq!(good + failed, 100);
}

#[test]
fn both_nodes_must_be_on_one_channel() {
    let mut world = world(&[0.0, 10.0], 0.0);
    tell(&mut world, 0, &Command::SetChannel { channel: 6 });
    send(&mut world, 0, mac(1), b"a");
    let events = run(&mut world, 200);
    assert_eq!(status(&events), [1]);
    assert_eq!(events.len(), 1);
    tell(&mut world, 1, &Command::SetChannel { channel: 6 });
    send(&mut world, 0, mac(1), b"b");
    let events = run(&mut world, 200);
    assert_eq!(status(&events), [0]);
    assert!(
        events
            .iter()
            .any(|(_, _, e)| matches!(e, Event::NowRx { channel: 6, .. }))
    );
    // Negative: channel 14 and 0 change nothing.
    for channel in [0, 14] {
        tell(&mut world, 1, &Command::SetChannel { channel });
        send(&mut world, 0, mac(1), b"c");
        assert_eq!(status(&run(&mut world, 200)), [0]);
    }
}

#[test]
fn key_travels_with_the_frame() {
    let mut world = world(&[0.0, 10.0], 0.0);
    let key = Some([1, 2, 3, 4, 5, 6, 7, 8]);
    let command = Command::NowSend {
        iface: Iface::Sta,
        dst: mac(1),
        key,
        data: b"k".to_vec(),
    };
    tell(&mut world, 0, &command);
    let events = run(&mut world, 20);
    let seen = events.iter().find_map(|(_, _, event)| match event {
        Event::NowRx { key, data, .. } => Some((*key, data.clone())),
        _ => None,
    });
    assert_eq!(seen, Some((key, b"k".to_vec())));
    assert_eq!(status(&events), [0]);
}

#[test]
fn access_point_interface_sends_and_receives() {
    let mut world = world(&[0.0, 10.0], 0.0);
    start(&mut world, 1, 2);
    send(&mut world, 0, ap_mac(1), b"to ap");
    let events = run(&mut world, 50);
    assert_eq!(received(&events, "n1"), [b"to ap"]);
    assert_eq!(status(&events), [0]);
    // Negative: node 1 has no station now. Its station address still
    // acknowledges nothing to the firmware, and it cannot send as one.
    send(&mut world, 1, mac(0), b"no");
    let events = run(&mut world, 50);
    assert_eq!(status(&events), [1]);
    assert_eq!(received(&events, "n0"), Vec::<Vec<u8>>::new());
}

/// A frame sent during a scan goes out when the radio is back.
#[test]
fn a_scan_delays_the_frame() {
    let mut world = world(&[0.0, 10.0], 0.0);
    let scan = Command::Scan {
        ssid: Vec::new(),
        channel: 11,
        show_hidden: false,
        dwell_ms: 50,
    };
    tell(&mut world, 0, &scan);
    send(&mut world, 0, mac(1), b"late");
    let events = run(&mut world, 49);
    assert_eq!(events, []);
    let events = run(&mut world, 20);
    assert_eq!(received(&events, "n1"), [b"late"]);
    assert_eq!(status(&events), [0]);
}

/// Not started, and a peer that stopped its Wi-Fi.
#[test]
fn stopped_wifi_fails() {
    let mut world = world(&[0.0, 10.0], 0.0);
    tell(&mut world, 1, &Command::Stop);
    send(&mut world, 0, mac(1), b"x");
    let events = run(&mut world, 200);
    assert_eq!((status(&events), events.len()), (vec![1], 1));
    send(&mut world, 1, mac(0), b"y");
    let events = run(&mut world, 200);
    assert_eq!((status(&events), events.len()), (vec![1], 1));
}
