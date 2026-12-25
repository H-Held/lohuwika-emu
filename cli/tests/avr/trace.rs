// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Protocol trace of the AVR examples (emu#012). `traces/atmega328p_*.jsonl`
//! are recorded sessions. To record them again after a wanted change: run
//! these tests and copy `target/tmp/avr-<name>.jsonl`.
//!
//! Test-Change TC-009-3: line 2 (endpoint `hello`) offers `pwm`, `bytes`
//! 1010 to 1016 (emu#009 R1, decisions/closed/2026-12-19-009-trace-hello-golden.md).

mod speed_medium {
    use super::super::*;
    use lohuwika_emu_bridge::protocol::item::to_json;
    use lohuwika_emu_bridge::trace::{Dir, Trace};

    /// Firmware, pins, engine input at 2 ms, end.
    struct Example {
        name: &'static str,
        pins: &'static [(&'static str, &'static str)],
        input: Vec<u8>,
        end: u64,
    }

    fn example(name: &'static str) -> Example {
        let (pins, input, end): (&[_], &[u8], _) = match name {
            "blink" => (&[("PB1", "out")], b"", 2_000 * MS),
            "pwm" => (&[("PD6", "out")], b"", 5 * MS),
            "adc" => (&[("PC0", "adc"), ("PD1", "out")], b"", 40 * MS),
            "uart_echo" => (&[("PD0", "in"), ("PD1", "out")], b"ABC", 10 * MS),
            other => panic!("no example {other}"),
        };
        Example {
            name,
            pins,
            input: input.to_vec(),
            end,
        }
    }

    fn file(name: &str) -> String {
        format!("{}/avr-{name}.jsonl", env!("CARGO_TARGET_TMPDIR"))
    }

    fn golden(name: &str) -> String {
        format!(
            "{}/tests/traces/atmega328p_{name}.jsonl",
            env!("CARGO_MANIFEST_DIR")
        )
    }

    /// Runs `example` with a trace into `path`. Returns every message the
    /// client sent (`in`) or received (`out`), in order.
    fn record(example: &Example, path: &str, extra: &[&str]) -> Vec<(Dir, Message)> {
        let hex = firmware(&format!("{}.hex", example.name));
        let mut args = vec!["serve", "--target", "atmega328p", "--firmware", &hex];
        args.extend(["--encoding", "json", "--trace", path]);
        args.extend(extra);
        let mut child = spawn_in(&root(), &args);
        let spec = common::read_listening(&mut child).unwrap();
        let mut client = Client::connect(&spec, Encoding::Json);
        // Up to 1000 steps: no 100 ms wait after each.
        client.no_drain();
        let hello = client.hello_with(&["sample", "uart"]);
        client.pinmap_modes("atmega328p", example.pins);
        let mut seen = vec![
            (Dir::In, Client::engine_hello((0, 0), &["sample", "uart"])),
            (Dir::Out, Message::Hello(hello)),
        ];
        // Bytes `sent..` of the input are not applied yet.
        let start = |byte: usize| 2 * MS + byte as u64 * (10_000_000_000_000 / 9600);
        let mut sent = 0;
        while client.accepted_time() < example.end {
            if sent < example.input.len() {
                let uart = Message::Uart(Uart {
                    t: start(sent),
                    pin: "PD0".to_string(),
                    baud: 9600,
                    format: "8N1".to_string(),
                    data: example.input[sent..].to_vec(),
                });
                client.send(&uart);
                seen.push((Dir::In, uart));
            }
            let until = example.end;
            seen.push((Dir::In, Message::Advance { until }));
            for message in client.advance_answering(until, &|_| 2.5).unwrap() {
                let value = match &message {
                    Message::Sample { id, t, pin } => Some(Message::Value {
                        id: *id,
                        t: *t,
                        pin: pin.clone(),
                        volts: 2.5,
                    }),
                    _ => None,
                };
                seen.push((Dir::Out, message));
                seen.extend(value.map(|value| (Dir::In, value)));
            }
            // DRAFT.md section 7: bytes that start after the stop are
            // discarded, the engine sends them again.
            while sent < example.input.len() && start(sent) <= client.accepted_time() {
                sent += 1;
            }
        }
        close(client, child);
        seen.push((
            Dir::In,
            Message::Bye(lohuwika_emu_bridge::protocol::ByeReason::Done),
        ));
        seen
    }

    fn replay(path: &str, name: &str) -> (Option<i32>, String, String) {
        let hex = firmware(&format!("{name}.hex"));
        let args = ["replay", path, "--target", "atmega328p", "--firmware", &hex];
        finish(spawn_in(&root(), &args))
    }

    #[test]
    fn blink_trace_has_every_message() {
        // C1, C2, C6, C8
        let blink = example("blink");
        let (a, b) = (file("blink-a"), file("blink-b"));
        let seen = record(&blink, &a, &[]);
        record(&blink, &b, &[]);
        assert_eq!(std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
        let trace = Trace::read(Path::new(&a)).unwrap();
        // The client helper does not return the pinmap it sent.
        let traced: Vec<_> = trace
            .records
            .iter()
            .filter(|r| r.kind != "pinmap")
            .map(|r| (r.dir, to_json(r.msg.as_ref().unwrap())))
            .collect();
        let seen: Vec<_> = seen
            .iter()
            .map(|(dir, message)| (*dir, to_json(&message.to_item())))
            .collect();
        assert_eq!(traced, seen);
        assert_eq!(trace.records.len(), seen.len() + 1);
        assert_eq!(trace.records[2].kind, "pinmap");
        assert_eq!(
            replay(&a, "blink"),
            (
                Some(0),
                format!("replay ok: {} messages\n", seen.len() + 1),
                String::new()
            )
        );
        let (code, json, _) = finish(spawn_in(&root(), &["trace", "stats", &a, "--json"]));
        assert_eq!(code, Some(0));
        for kind in ["advance", "edge", "stopped"] {
            let tag = format!("{{\"type\":\"{kind}\"");
            let count = seen.iter().filter(|(_, m)| m.starts_with(&tag)).count();
            assert!(count >= 3, "{kind}: {count}");
            let dir = if kind == "advance" { "in" } else { "out" };
            let entry = format!("{tag},\"dir\":\"{dir}\",\"count\":{count},");
            assert!(json.contains(&entry), "{entry} not in {json}");
        }
    }

    #[test]
    fn replay_with_other_firmware_names_the_difference() {
        // C7
        let path = golden("blink");
        let (code, stdout, stderr) = replay(&path, "pwm");
        assert_eq!((code, stdout.as_str()), (Some(1), ""));
        assert!(
            stderr.contains("error EMU034: replay differs at seq 5: expected {\"type\":\"edge\"")
                && stderr.contains(", got {\"type\":\""),
            "{stderr}"
        );
    }

    #[test]
    fn long_uart_message_is_whole_or_cut_on_request() {
        // C4, C5
        let mut echo = example("uart_echo");
        echo.input = (0..1000u32).map(|n| (n % 251) as u8).collect();
        echo.end = 1_100 * MS;
        let (whole, cut) = (file("uart-whole"), file("uart-cut"));
        let seen = record(&echo, &whole, &[]);
        let echoed: usize = seen
            .iter()
            .filter(|(dir, _)| *dir == Dir::Out)
            .map(|(_, m)| match m {
                Message::Uart(uart) => uart.data.len(),
                _ => 0,
            })
            .sum();
        assert_eq!(echoed, 1000);
        let text = std::fs::read_to_string(&whole).unwrap();
        assert!(!text.contains("truncated"));
        let trace = Trace::parse(text.as_bytes()).unwrap();
        assert_eq!(
            to_json(trace.records[3].msg.as_ref().unwrap()),
            to_json(&seen[2].1.to_item())
        );
        assert_eq!(replay(&whole, "uart_echo").0, Some(0));
        record(&echo, &cut, &["--trace-max-msg-bytes", "64"]);
        let text = std::fs::read_to_string(&cut).unwrap();
        let line = text.lines().nth(3).unwrap();
        assert!(
            line.contains("\"truncated\":true,\"type\":\"uart\",\"msg\":\"") && line.len() < 200,
            "{line}"
        );
    }

    #[test]
    fn recorded_examples_replay() {
        // R6
        let names = ["blink", "pwm", "adc", "uart_echo"];
        for name in names {
            record(&example(name), &file(name), &[]);
        }
        for name in names {
            let path = golden(name);
            let (code, stdout, stderr) = replay(&path, name);
            assert_eq!(code, Some(0), "{name}: {stderr}");
            let messages = std::fs::read_to_string(&path).unwrap().lines().count();
            assert!(messages > 8, "{name}: {messages}");
            assert_eq!(
                stdout,
                format!("replay ok: {messages} messages\n"),
                "{name}"
            );
        }
    }
}
