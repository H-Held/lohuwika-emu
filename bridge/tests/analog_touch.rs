// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Message `analog` with pin mode `dac`, and pin mode `touch` (emu#074):
//! codec and receiver rules against the conformance vectors of LoHuWiKa
//! `docs/protocol/conformance/` (`analog.jsonl`, `touch.jsonl`,
//! `negative-integers.jsonl`, copied verbatim, LoHuWiKa `dev` eae805a2), and
//! the endpoint rules with a fake adapter.

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod client;

use std::collections::VecDeque;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

use client::Client;
use lohuwika_emu_bridge::protocol::item::{Item, from_json, to_json};
use lohuwika_emu_bridge::protocol::{
    Encoding, Endpoint, Failure, Hello, Message, Mode, Outcome, PinInfo, PinMapping, Pinmap, Role,
    StopReason, TargetInfo, decode, encode,
};
use lohuwika_emu_bridge::{Adapter, DacEvent, Error, Level, PinCaps, PinEvent, SimTime, Stop};

fn field<'a>(item: &'a Item, key: &str) -> &'a Item {
    find(item, key).unwrap_or_else(|| panic!("no field '{key}'"))
}

fn find<'a>(item: &'a Item, key: &str) -> Option<&'a Item> {
    let Item::Map(map) = item else {
        panic!("not a map: {item:?}")
    };
    map.iter()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
}

fn text(item: &Item) -> &str {
    match item {
        Item::Text(text) => text,
        other => panic!("not a text: {other:?}"),
    }
}

fn texts(item: &Item) -> Vec<&str> {
    match item {
        Item::List(list) => list.iter().map(text).collect(),
        other => panic!("not a list: {other:?}"),
    }
}

fn uint(item: &Item) -> u64 {
    match item {
        Item::Int(value) => u64::try_from(*value).unwrap(),
        other => panic!("not an integer: {other:?}"),
    }
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

/// Inputs that reached the adapter: `(time, pin, "touch" or "edge", level)`.
type Inputs = Arc<Mutex<Vec<(u64, String, &'static str, bool)>>>;

/// Adapter with an output `PB5`, a DAC on `DAC1` and a touch pad `T1`.
#[derive(Default)]
struct Fake {
    pins: Vec<String>,
    now: SimTime,
    stops: VecDeque<Stop>,
    inputs: Inputs,
}

impl Fake {
    fn new(stops: Vec<Stop>) -> Self {
        Self {
            pins: owned(&["PB5", "DAC1", "T1"]),
            stops: stops.into(),
            ..Self::default()
        }
    }
}

impl Adapter for Fake {
    fn pins(&self) -> &[String] {
        &self.pins
    }

    fn now(&self) -> SimTime {
        self.now
    }

    fn level(&self, _: &str) -> Result<Level, Error> {
        Ok(Level::Low)
    }

    fn advance(&mut self, until: SimTime) -> Result<Stop, Error> {
        let time = match self.stops.front() {
            Some(Stop::Dac(event)) => event.time,
            Some(Stop::Event(event)) => event.time,
            _ => until,
        };
        if time <= until
            && let Some(stop) = self.stops.pop_front()
        {
            self.now = time;
            return Ok(stop);
        }
        self.now = until;
        Ok(Stop::Reached(until))
    }

    fn caps(&self, _: &str) -> PinCaps {
        PinCaps {
            output: true,
            input: true,
            ..PinCaps::default()
        }
    }

    fn capabilities(&self) -> Vec<String> {
        owned(&["pwm", "dac", "touch"])
    }

    fn dac(&self, pin: &str) -> bool {
        pin == "DAC1"
    }

    fn touch(&self, pin: &str) -> bool {
        pin == "T1"
    }

    fn input_edge(&mut self, time: SimTime, pin: &str, level: Level) -> Result<(), Error> {
        let entry = (time.as_ps(), pin.to_string(), "edge", level == Level::High);
        self.inputs.lock().unwrap().push(entry);
        Ok(())
    }

    fn input_touch(&mut self, time: SimTime, pin: &str, touched: bool) -> Result<(), Error> {
        let entry = (time.as_ps(), pin.to_string(), "touch", touched);
        self.inputs.lock().unwrap().push(entry);
        Ok(())
    }
}

fn target() -> TargetInfo {
    let pin = |name: &str, modes: &[Mode]| PinInfo {
        name: name.to_string(),
        modes: modes.to_vec(),
    };
    TargetInfo {
        id: "scripted".to_string(),
        name: "Fake".to_string(),
        resolution_ps: 1,
        pins: vec![
            pin("PB5", &[Mode::Out, Mode::In]),
            pin("DAC1", &[Mode::Out, Mode::In, Mode::Dac]),
            pin("T1", &[Mode::Out, Mode::In, Mode::Touch]),
        ],
    }
}

fn pinmap(pins: &[(&str, &str)]) -> Message {
    Message::Pinmap(Pinmap {
        target: "scripted".to_string(),
        pins: pins
            .iter()
            .map(|(pin, mode)| PinMapping {
                pin: (*pin).to_string(),
                node: format!("n_{pin}"),
                mode: (*mode).to_string(),
                thresholds: ["in", "touch"].contains(mode).then_some((1.0, 2.0)),
            })
            .collect(),
    })
}

/// Endpoint after the handshake with an engine that offers `caps`.
fn endpoint(fake: Fake, caps: &[&str]) -> (Endpoint, Hello) {
    let offered = fake.capabilities();
    let mut endpoint = Endpoint::new(target(), Box::new(fake), offered).unwrap();
    let replies = endpoint
        .handle(Client::engine_hello((0, 0), caps))
        .unwrap()
        .0;
    match replies.into_iter().next() {
        Some(Message::Hello(hello)) => (endpoint, hello),
        other => panic!("{other:?}"),
    }
}

fn refused(result: Result<(Vec<Message>, Outcome), Failure>) -> String {
    match result {
        Err(Failure::Protocol(error)) => format!("{}: {}", error.code, error.text),
        other => panic!("{other:?}"),
    }
}

/// Engine side of one endpoint message (test client): handshake with
/// `agreed`, `pins` mapped, `t_acc` reached, then the message in `advance`.
fn receive(
    agreed: &[&str],
    pins: &[(&str, &str)],
    t_acc: u64,
    until: u64,
    message: &[u8],
) -> Result<(), String> {
    let hello = Message::Hello(Hello {
        role: Role::Endpoint,
        protocol: (0, 0),
        software: ("fake".to_string(), "0".to_string()),
        capabilities: owned(agreed),
        timeout_ms: None,
        selected: Some(0),
        targets: Some(vec![target()]),
    });
    let stopped = |at, reason| encode(&Message::Stopped { at, reason }, Encoding::Json);
    let mut stream = encode(&hello, Encoding::Json);
    if t_acc > 0 {
        stream.extend(stopped(t_acc, StopReason::Horizon));
    }
    stream.extend(message);
    stream.push(b'\n');
    let at = uint(field(&from_json(message).unwrap(), "t"));
    stream.extend(stopped(at, StopReason::Event));
    let mut client = Client::new(
        Box::new(Cursor::new(stream)),
        Box::new(std::io::sink()),
        Encoding::Json,
    );
    client.no_drain();
    client.hello_with(agreed);
    client.pinmap_modes("scripted", pins);
    if t_acc > 0 {
        client.advance(t_acc).unwrap();
    }
    client.advance(until).map(|_| ())
}

/// One vector of kind `message` whose receiver is this endpoint.
fn to_endpoint(case: &Item, name: &str, pins: &[(&str, &str)]) -> Result<(), String> {
    let (mut endpoint, _) = endpoint(Fake::new(Vec::new()), &texts(field(case, "agreed")));
    endpoint.handle(pinmap(pins)).unwrap();
    let t_acc = uint(field(case, "t_acc"));
    if t_acc > 0 {
        endpoint.handle(Message::Advance { until: t_acc }).unwrap();
    }
    let raw = to_json(field(case, "message"));
    let message = decode(raw.as_bytes(), Encoding::Json, Role::Engine)
        .map_err(|error| format!("{}: {}", error.code, error.text))?;
    match endpoint.handle(message) {
        Ok(_) => Ok(()),
        Err(Failure::Protocol(error)) => Err(format!("{}: {}", error.code, error.text)),
        Err(other) => panic!("{name}: {other:?}"),
    }
}

/// One vector of kind `message` whose receiver is an engine.
fn to_engine(case: &Item, name: &str, pins: &[(&str, &str)], expect: &Item) {
    let raw = to_json(field(case, "message"));
    let agreed = texts(field(case, "agreed"));
    let decoded = decode(raw.as_bytes(), Encoding::Json, Role::Endpoint);
    let run = || {
        receive(
            &agreed,
            pins,
            uint(field(case, "t_acc")),
            uint(field(case, "until")),
            raw.as_bytes(),
        )
    };
    if matches!(expect, Item::Text(_)) {
        decoded.unwrap_or_else(|error| panic!("{name}: {error}"));
        run().unwrap_or_else(|rule| panic!("{name}: {rule}"));
        return;
    }
    let (code, wanted) = (text(field(expect, "code")), text(field(expect, "text")));
    match (code, decoded) {
        ("P0004", decoded) => {
            let error = decoded.expect_err(name);
            assert_eq!(error.code.to_string(), code, "{name}");
            assert_eq!(error.text, wanted, "{name}");
        }
        ("P0008", decoded) => {
            // Only an engine receives `analog`; the state check of this
            // endpoint gives the same text for it.
            let (mut endpoint, _) = endpoint(Fake::new(Vec::new()), &agreed);
            assert_eq!(
                refused(endpoint.handle(decoded.unwrap())),
                format!("{code}: {wanted}"),
                "{name}"
            );
        }
        (_, decoded) => {
            // Pin, capability and time: rules of the test client.
            decoded.unwrap_or_else(|error| panic!("{name}: {error}"));
            let rule = run().expect_err(name);
            let start = match code {
                "P0002" | "P0010" => "rule: '".to_string(),
                _ => format!("rule {code}: "),
            };
            assert!(rule.starts_with(&start), "{name}: {rule}");
        }
    }
}

#[test]
fn conformance_vectors_of_the_draft() {
    let mut checked = [0, 0];
    for (file, vectors) in [
        include_str!("conformance/analog.jsonl"),
        include_str!("conformance/touch.jsonl"),
    ]
    .into_iter()
    .enumerate()
    {
        for line in vectors.lines().filter(|line| !line.trim().is_empty()) {
            let case = from_json(line.as_bytes()).unwrap();
            let name = text(field(&case, "case"));
            if text(field(&case, "kind")) == "handshake" {
                let offered = owned(&texts(field(&case, "endpoint")));
                let mut endpoint =
                    Endpoint::new(target(), Box::new(Fake::new(Vec::new())), offered).unwrap();
                endpoint
                    .handle(Client::engine_hello((0, 0), &texts(field(&case, "engine"))))
                    .unwrap();
                assert_eq!(
                    endpoint.agreed_capabilities(),
                    texts(field(&case, "agreed")),
                    "{name}"
                );
            } else {
                let Item::Map(pins) = field(&case, "pins") else {
                    panic!("{name}: pins")
                };
                let pins: Vec<(&str, &str)> = pins
                    .iter()
                    .map(|(pin, mode)| (pin.as_str(), text(mode)))
                    .collect();
                let expect = field(&case, "expect");
                if text(field(&case, "receiver")) == "endpoint" {
                    let result = to_endpoint(&case, name, &pins);
                    let wanted = match expect {
                        Item::Text(_) => Ok(()),
                        _ => Err(format!(
                            "{}: {}",
                            text(field(expect, "code")),
                            text(field(expect, "text"))
                        )),
                    };
                    assert_eq!(result, wanted, "{name}");
                } else {
                    to_engine(&case, name, &pins, expect);
                }
            }
            checked[file] += 1;
        }
    }
    assert_eq!(checked, [25, 12]);
}

#[test]
fn negative_integers_in_both_encodings() {
    let mut checked = 0;
    for line in include_str!("conformance/negative-integers.jsonl").lines() {
        let case = from_json(line.as_bytes()).unwrap();
        let name = text(field(&case, "case"));
        let json = to_json(field(&case, "message")).into_bytes();
        let hex = text(field(&case, "cbor"));
        let cbor: Vec<u8> = (0..hex.len() / 2)
            .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
            .collect();
        for (raw, encoding) in [(json, Encoding::Json), (cbor, Encoding::Cbor)] {
            let decoded = decode(&raw, encoding, Role::Endpoint);
            if let Some(Item::Float(want)) = find(&case, "volts") {
                match decoded.unwrap() {
                    Message::Analog {
                        volts: Some(volts), ..
                    } => assert_eq!(volts.to_bits(), want.to_bits(), "{name}"),
                    other => panic!("{name}: {other:?}"),
                }
            } else {
                let expect = field(&case, "expect");
                let error = decoded.expect_err(name);
                assert_eq!(
                    error.code.to_string(),
                    text(field(expect, "code")),
                    "{name}"
                );
                assert_eq!(error.text, text(field(expect, "text")), "{name}");
            }
            checked += 1;
        }
    }
    assert_eq!(checked, 14);
}

fn dac(t: u64, pin: &str, microvolts: Option<i64>) -> Stop {
    Stop::Dac(DacEvent {
        time: SimTime::from_ps(t),
        pin: pin.to_string(),
        microvolts,
    })
}

fn analog(t: u64, volts: Option<f64>) -> Message {
    Message::Analog {
        t,
        pin: "DAC1".to_string(),
        volts,
    }
}

fn stopped(at: u64, reason: StopReason) -> Message {
    Message::Stopped { at, reason }
}

fn advance(endpoint: &mut Endpoint, until: u64) -> Vec<Message> {
    endpoint.handle(Message::Advance { until }).unwrap().0
}

#[test]
fn a_dac_change_is_an_early_stop() {
    let stops = vec![dac(1000, "DAC1", Some(1_650_000)), dac(1500, "DAC1", None)];
    let (mut endpoint, _) = endpoint(Fake::new(stops), &["dac"]);
    endpoint.handle(pinmap(&[("DAC1", "dac")])).unwrap();
    assert_eq!(
        advance(&mut endpoint, 5000),
        [analog(1000, Some(1.65)), stopped(1000, StopReason::Event)]
    );
    assert_eq!(
        advance(&mut endpoint, 5000),
        [analog(1500, None), stopped(1500, StopReason::Event)]
    );
    assert_eq!(
        advance(&mut endpoint, 5000),
        [stopped(5000, StopReason::Horizon)]
    );
}

#[test]
fn a_dac_change_on_another_mode_is_not_sent() {
    // Negative: `DAC1` mapped as `out` (or not mapped) gets no `analog`, and
    // a `dac` pin gets no `edge`.
    let edge = Stop::Event(PinEvent {
        time: SimTime::from_ps(1200),
        pin: "DAC1".to_string(),
        level: Level::High,
    });
    for (pins, stops) in [
        (
            [("DAC1", "out")],
            vec![dac(1000, "DAC1", Some(1_000_000)), dac(1100, "DAC1", None)],
        ),
        ([("PB5", "out")], vec![dac(1000, "DAC1", Some(1_000_000))]),
        ([("DAC1", "dac")], vec![edge]),
    ] {
        let (mut endpoint, _) = endpoint(Fake::new(stops), &["dac"]);
        endpoint.handle(pinmap(&pins)).unwrap();
        assert_eq!(
            advance(&mut endpoint, 5000),
            [stopped(5000, StopReason::Horizon)],
            "{pins:?}"
        );
    }
}

#[test]
fn touch_edges_reach_the_adapter_as_touch() {
    let fake = Fake::new(Vec::new());
    let inputs = Arc::clone(&fake.inputs);
    let (mut endpoint, _) = endpoint(fake, &["touch"]);
    endpoint
        .handle(pinmap(&[("T1", "touch"), ("PB5", "in")]))
        .unwrap();
    for (t, pin, level) in [(0, "T1", 1), (10, "PB5", 1), (20, "T1", 0)] {
        let pin = pin.to_string();
        endpoint.handle(Message::Edge { t, pin, level }).unwrap();
    }
    assert_eq!(
        *inputs.lock().unwrap(),
        [
            (0, "T1".to_string(), "touch", true),
            (10, "PB5".to_string(), "edge", true),
            (20, "T1".to_string(), "touch", false),
        ]
    );
    // Negative: a touch pin has no UART.
    let uart = Message::Uart(lohuwika_emu_bridge::protocol::Uart {
        t: 30,
        pin: "T1".to_string(),
        baud: 9600,
        format: "8N1".to_string(),
        data: vec![0x55],
    });
    let (mut endpoint, _) = self::endpoint(Fake::new(Vec::new()), &["touch"]);
    endpoint.handle(pinmap(&[("T1", "touch")])).unwrap();
    assert!(refused(endpoint.handle(uart)).starts_with("P0009: message 'uart'"));
}

#[test]
fn an_engine_without_the_capabilities_sees_the_old_hello() {
    // An older engine refuses the mode names (DRAFT.md section 5): they and
    // their capabilities are listed only for an engine that offers them.
    let modes = |hello: &Hello| -> Vec<Vec<Mode>> {
        let targets = hello.targets.as_ref().unwrap();
        targets[0].pins.iter().map(|p| p.modes.clone()).collect()
    };
    let plain = vec![Mode::Out, Mode::In];
    let (mut old, hello) = endpoint(Fake::new(Vec::new()), &["pwm"]);
    assert_eq!(hello.capabilities, ["pwm"]);
    assert_eq!(modes(&hello), [plain.clone(), plain.clone(), plain.clone()]);
    assert_eq!(
        refused(old.handle(pinmap(&[("DAC1", "dac")]))),
        "P0010: invalid value for 'pins[0].mode' in 'pinmap': mode 'dac' not offered by pin 'DAC1'"
    );
    let (_, hello) = endpoint(Fake::new(Vec::new()), &["dac"]);
    assert_eq!(hello.capabilities, ["pwm", "dac"]);
    assert_eq!(
        modes(&hello),
        [
            plain.clone(),
            vec![Mode::Out, Mode::In, Mode::Dac],
            plain.clone()
        ]
    );
    let (mut new, hello) = endpoint(Fake::new(Vec::new()), &["dac", "touch"]);
    assert_eq!(hello.capabilities, ["pwm", "dac", "touch"]);
    assert_eq!(modes(&hello)[2], [Mode::Out, Mode::In, Mode::Touch]);
    // Negative: a pin without the function.
    assert_eq!(
        refused(new.handle(pinmap(&[("PB5", "touch")]))),
        "P0010: invalid value for 'pins[0].mode' in 'pinmap': mode 'touch' not offered by pin 'PB5'"
    );
}
