// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Emulator errors reach the engine as `bye` `P0014` (emu#010, DRAFT.md
//! 9.13): a fake adapter that fails in `advance`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod client;

use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use client::{Client, Got, STEP};
use lohuwika_emu_bridge::protocol::{Encoding, Endpoint, Message, Mode, PinInfo, TargetInfo};
use lohuwika_emu_bridge::session::{self, SessionEnd};
use lohuwika_emu_bridge::trace::{Trace, TraceOptions, TraceWriter, replay};
use lohuwika_emu_bridge::transport::{ListenSpec, Listener};
use lohuwika_emu_bridge::{Adapter, Error, Level, SimTime, Stop};

/// Fails at the first `advance` after `delay`, or never.
struct Failing {
    pins: Vec<String>,
    now: SimTime,
    error: Option<Error>,
    delay: Duration,
}

impl Adapter for Failing {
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
        thread::sleep(self.delay);
        if let Some(error) = self.error.take() {
            return Err(error);
        }
        self.now = until;
        Ok(Stop::Reached(until))
    }
}

fn endpoint(error: Option<Error>, delay: Duration) -> Endpoint {
    let target = TargetInfo {
        id: "fake".to_string(),
        name: "Fake".to_string(),
        resolution_ps: 1,
        pins: vec![PinInfo {
            name: "LED".to_string(),
            modes: vec![Mode::Out],
        }],
    };
    let adapter = Failing {
        pins: vec!["LED".to_string()],
        now: SimTime::default(),
        error,
        delay,
    };
    Endpoint::new(target, Box::new(adapter), Vec::new()).unwrap()
}

fn adc() -> Error {
    Error::AdcUnmapped { channel: 0 }
}

fn start(mut endpoint: Endpoint, encoding: Encoding) -> (Client, JoinHandle<SessionEnd>) {
    let listener = Listener::bind(&ListenSpec::parse("tcp:127.0.0.1:0").unwrap()).unwrap();
    let spec = listener.spec().to_string();
    let handle = thread::spawn(move || session::serve(&listener, encoding, &mut endpoint).unwrap());
    let mut client = Client::connect(&spec, encoding);
    client.hello();
    client.pinmap("fake", &["LED"]);
    (client, handle)
}

#[test]
fn emulator_error_is_bye_p0014_then_close() {
    for encoding in [Encoding::Json, Encoding::Cbor] {
        let (mut client, handle) = start(endpoint(Some(adc()), Duration::ZERO), encoding);
        client.send(&Message::Advance { until: 1000 });
        assert_eq!(
            client.expect_endpoint_error(),
            "EMU012: ADC channel 0 has no mapped node"
        );
        // stderr and exit code of `serve` come from this.
        assert_eq!(handle.join().unwrap(), SessionEnd::Adapter(adc()));
    }
}

#[test]
fn run_without_error_sends_no_p0014() {
    let (mut client, handle) = start(endpoint(None, Duration::ZERO), Encoding::Json);
    assert_eq!(client.advance(1000).unwrap().len(), 1);
    client.bye();
    assert_eq!(handle.join().unwrap(), SessionEnd::Done);
}

#[test]
fn long_message_is_cut_to_the_limit_of_bye() {
    // `ä` has 2 bytes and starts at an odd offset: 1024 bytes would end
    // inside one, so the text ends before it.
    let error = Error::Emulator {
        text: format!("x{}", "ä".repeat(2000)),
    };
    let (mut client, handle) = start(
        endpoint(Some(error.clone()), Duration::ZERO),
        Encoding::Cbor,
    );
    client.send(&Message::Advance { until: 1000 });
    let text = client.expect_endpoint_error();
    assert!(text.starts_with("EMU015: xää") && text.ends_with('ä'));
    assert_eq!("endpoint error: ".len() + text.len(), 1023);
    assert_eq!(handle.join().unwrap(), SessionEnd::Adapter(error));
}

#[test]
fn client_gone_before_the_error_does_not_hang() {
    let delay = Duration::from_millis(300);
    let (mut client, handle) = start(endpoint(Some(adc()), delay), Encoding::Json);
    let started = Instant::now();
    client.send(&Message::Advance { until: 1000 });
    drop(client);
    let end = handle.join().unwrap();
    assert!(started.elapsed() < STEP, "{:?}", started.elapsed());
    assert_eq!(end, SessionEnd::Lost);
}

fn file(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("endpoint-error-{name}.jsonl"))
}

#[test]
fn trace_holds_the_error_and_replay_compares_it() {
    let path = file("trace");
    let mut traced = endpoint(Some(adc()), Duration::ZERO);
    traced.set_trace(TraceWriter::create(&path, TraceOptions::default()).unwrap());
    let (mut client, handle) = start(traced, Encoding::Json);
    client.send(&Message::Advance { until: 1000 });
    client.expect_endpoint_error();
    handle.join().unwrap();

    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.lines().count(), 5, "{text}");
    let trace = Trace::parse(text.as_bytes()).unwrap();
    let same = replay(&trace, &mut endpoint(Some(adc()), Duration::ZERO)).unwrap();
    assert_eq!((same.messages, same.note), (5, None));

    // The emulator no longer fails.
    let fixed = replay(&trace, &mut endpoint(None, Duration::ZERO)).unwrap_err();
    assert_eq!(fixed.code(), "EMU034");
    assert!(
        fixed.to_string().starts_with(
            "replay differs at seq 5: expected {\"type\":\"bye\",\"reason\":\"error\",\
             \"code\":\"P0014\""
        ),
        "{fixed}"
    );

    // A lost connection does not hide an emulator error of the replay.
    let lost: Vec<&str> = text.lines().take(4).collect();
    let lost = Trace::parse(lost.join("\n").as_bytes()).unwrap();
    let error = replay(&lost, &mut endpoint(Some(adc()), Duration::ZERO)).unwrap_err();
    assert_eq!(error.code(), "EMU034");
    assert!(
        error
            .to_string()
            .starts_with("replay differs at seq 5: expected no message, got {")
            && error.to_string().contains("EMU012"),
        "{error}"
    );
}

#[test]
fn endpoint_closes_after_p0014_even_if_the_client_stays() {
    let (mut client, handle) = start(endpoint(Some(adc()), Duration::ZERO), Encoding::Json);
    client.send(&Message::Advance { until: 1000 });
    assert!(matches!(client.recv(STEP), Got::Message(Message::Bye(_))));
    // The client keeps its side open: T_BYE (1 s) ends the wait.
    assert_eq!(client.recv(Duration::from_millis(2500)), Got::Closed);
    assert_eq!(handle.join().unwrap(), SessionEnd::Adapter(adc()));
}
