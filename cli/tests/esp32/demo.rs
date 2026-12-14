// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The MSpice Authors

//! emu#020 on the `esp32s3` target: firmware of the product example
//! `examples/esp32s3/demo`. Module of `esp32.rs` (CI job `emulators`).
//! GPIO2 toggles every 1 ms, UART0 (GPIO43) sends `tick <n>\r\n` every 10 ms
//! (tick 0 with the first GPIO2 edge), a rising edge on GPIO4 sends
//! `btn\r\n`.
//!
//! The 20 ms run starts 0.5 ms before the first GPIO2 edge: the firmware
//! starts after the boot (about 41 ms), not at 0.
//!
//! GPIO4 input: the target offers mode `in` only on `EN`, strapping and UART
//! RX pins (gap emu#046). The `btn` tests are ignored until then; a test of
//! today's behaviour shows the change.

mod speed_medium {
    use std::process::Child;

    use crate::client::{Client, STEP};
    use crate::common::{finish, read_listening, spawn_in};
    use mspice_emu_bridge::protocol::{Encoding, Message};

    const US: u64 = 1_000_000;
    const MS: u64 = 1_000_000_000;
    const FIRMWARE: &str = "downloads/examples/esp32s3/demo.bin";
    /// R4: toggle period 1 ms, tolerance 1 %.
    const TOGGLE: u64 = MS;
    const TOLERANCE: u64 = 10 * US;
    /// Tick lines 10 ms apart, same 1 %.
    const TICK: u64 = 10 * MS;
    const RUN: u64 = 20 * MS;
    const BEFORE: u64 = 500 * US;
    /// One `advance` over the boot (about 41 ms, see `esp32.rs`): 1 ms steps
    /// from 0 take about 30 s.
    const BOOT: u64 = 40 * MS;

    fn serve(pins: &[(&str, &str)]) -> (Child, Client) {
        let mut child = spawn_in(
            &crate::root(),
            &[
                "serve",
                "--target",
                "esp32s3",
                "--firmware",
                FIRMWARE,
                "--encoding",
                "json",
            ],
        );
        let Ok(spec) = read_listening(&mut child) else {
            let (code, _, stderr) = finish(child);
            panic!("serve did not start (exit {code:?}): {stderr}");
        };
        let mut client = Client::connect(&spec, Encoding::Json);
        client.hello_with(&["uart"]);
        client.pinmap_modes("esp32s3", pins);
        (child, client)
    }

    fn close(mut client: Client, child: Child) -> String {
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{stderr}");
        stderr
    }

    /// Output events up to `end` in horizons of at most `step`.
    /// Advances to `end` in `step` slices. Each GPIO4 input of `inputs` is
    /// sent when `t_acc` has reached its time: an edge after the granted
    /// horizon is P0007, one after an early stop is dropped.
    fn run(
        client: &mut Client,
        end: u64,
        step: u64,
        mut inputs: Vec<(u64, u8)>,
        events: &mut Vec<Message>,
    ) {
        inputs.sort_unstable();
        let mut inputs = inputs.into_iter().peekable();
        while client.accepted_time() < end {
            // An early stop (output event) drops inputs after it (DRAFT.md
            // section 7): run up to each input's time, send it at `t_acc`.
            while let Some((t, level)) = inputs.next_if(|&(t, _)| t <= client.accepted_time()) {
                assert!(t == client.accepted_time(), "test bug: input before t_acc");
                client.send(&Message::Edge {
                    t,
                    pin: "GPIO4".to_string(),
                    level,
                });
            }
            let mut until = (client.accepted_time() + step).min(end);
            if let Some(&(t, _)) = inputs.peek() {
                until = until.min(t);
            }
            for message in client.advance(until).unwrap() {
                if !matches!(message, Message::Stopped { .. }) {
                    events.push(message);
                }
            }
        }
    }

    fn edges(events: &[Message], pin: &str) -> Vec<(u64, u8)> {
        events
            .iter()
            .filter_map(|message| match message {
                Message::Edge { t, pin: p, level } if p == pin => Some((*t, *level)),
                _ => None,
            })
            .collect()
    }

    /// UART text of the messages from `from` up to `to` (both included).
    fn text(events: &[Message], from: u64, to: u64) -> String {
        let bytes: Vec<u8> = events
            .iter()
            .filter_map(|message| match message {
                Message::Uart(uart) if (from..=to).contains(&uart.t) => Some(uart.data.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// Start time of the first UART message with `byte` from `from`.
    fn first_byte(events: &[Message], byte: u8, from: u64) -> u64 {
        events
            .iter()
            .find_map(|message| match message {
                Message::Uart(uart) if uart.t >= from && uart.data.contains(&byte) => Some(uart.t),
                _ => None,
            })
            .unwrap()
    }

    /// Runs in 1 ms steps from `BOOT` until the first GPIO2 edge; its time.
    fn until_first_edge(client: &mut Client, events: &mut Vec<Message>) -> u64 {
        run(client, BOOT, BOOT, Vec::new(), events);
        assert!(
            edges(events, "GPIO2").is_empty(),
            "GPIO2 edge before {BOOT} ps: {events:?}"
        );
        loop {
            if let Some((t, _)) = edges(events, "GPIO2").first() {
                return *t;
            }
            assert!(
                client.accepted_time() < 200 * MS,
                "no GPIO2 edge: {events:?}"
            );
            let end = client.accepted_time() + MS;
            run(client, end, MS, Vec::new(), events);
        }
    }

    /// GPIO4 edges `(time, level)` from the first GPIO2 edge `t0`.
    type Inputs = fn(u64) -> Vec<(u64, u8)>;

    /// GPIO4 input of one run.
    enum Gpio4 {
        /// Not mapped.
        None,
        /// Mapped `in`; high at 1 ms (in the ROM, before the firmware) if
        /// `high`, then the edges `(time, level)` of `inputs(t0)` from the
        /// first GPIO2 edge `t0`.
        In { high: bool, inputs: Inputs },
    }

    /// One 20 ms run; returns `t0`, the events and stderr.
    fn demo_run(gpio4: &Gpio4) -> (u64, Vec<Message>, String) {
        let mut pins = vec![("GPIO2", "out"), ("GPIO43", "out")];
        let (high, inputs): (bool, Inputs) = match gpio4 {
            Gpio4::None => (false, |_| Vec::new()),
            Gpio4::In { high, inputs } => {
                pins.push(("GPIO4", "in"));
                (*high, *inputs)
            }
        };
        let (child, mut client) = serve(&pins);
        if high {
            client.send(&Message::Edge {
                t: MS,
                pin: "GPIO4".to_string(),
                level: 1,
            });
        }
        let mut events = Vec::new();
        let t0 = until_first_edge(&mut client, &mut events);
        run(
            &mut client,
            t0 - BEFORE + RUN,
            5 * MS,
            inputs(t0),
            &mut events,
        );
        let stderr = close(client, child);
        (t0, events, stderr)
    }

    #[test]
    fn demo_toggles_gpio2_and_sends_ticks() {
        // C2 (R4): 20 ms run: 20 edges on GPIO2, 1 ms +- 1 % apart, levels
        // alternate, first rising; "tick 0" then "tick 1", 10 ms +- 1 % apart.
        // C4 (edge case): no input edge, no "btn".
        let (t0, events, _) = demo_run(&Gpio4::None);
        let (from, to) = (t0 - BEFORE, t0 - BEFORE + RUN);
        let gpio2: Vec<_> = edges(&events, "GPIO2")
            .into_iter()
            .filter(|(t, _)| (from..to).contains(t))
            .collect();
        assert_eq!(gpio2.len(), 20, "{gpio2:?}");
        assert_eq!(gpio2[0].1, 1, "first edge rising: {gpio2:?}");
        for pair in gpio2.windows(2) {
            let gap = pair[1].0 - pair[0].0;
            assert!(
                gap.abs_diff(TOGGLE) <= TOLERANCE,
                "gap {gap} ps, expected {TOGGLE} ps +- 1 %: {gpio2:?}"
            );
            assert_ne!(pair[0].1, pair[1].1, "levels alternate: {gpio2:?}");
        }
        assert_eq!(text(&events, from, to), "tick 0\r\ntick 1\r\n");
        let tick0 = first_byte(&events, b't', from);
        let tick1 = first_byte(&events, b't', tick0 + 1);
        assert!(
            (tick1 - tick0).abs_diff(TICK) <= TICK / 100,
            "tick 0 at {tick0} ps, tick 1 at {tick1} ps"
        );
        for message in &events {
            if let Message::Uart(uart) = message {
                assert_eq!((uart.pin.as_str(), uart.format.as_str()), ("GPIO43", "8N1"));
            }
        }
    }

    #[test]
    fn gap_046_gpio4_has_no_input_mode() {
        // Today's behaviour (gap emu#046): `pinmap` with GPIO4 `in` is
        // refused, so the `btn` tests below cannot run yet.
        let mut child = spawn_in(
            &crate::root(),
            &[
                "serve",
                "--target",
                "esp32s3",
                "--firmware",
                FIRMWARE,
                "--encoding",
                "json",
            ],
        );
        let Ok(spec) = read_listening(&mut child) else {
            let (code, _, stderr) = finish(child);
            panic!("serve did not start (exit {code:?}): {stderr}");
        };
        let mut client = Client::connect(&spec, Encoding::Json);
        client.hello_with(&["uart"]);
        client.pinmap_modes("esp32s3", &[("GPIO2", "out"), ("GPIO4", "in")]);
        let (code, text) = client.expect_error(STEP);
        let (exit, _, _) = finish(child);
        assert_eq!(
            (code.as_str(), text.as_str()),
            (
                "P0010",
                "invalid value for 'pins[1].mode' in 'pinmap': mode 'in' not offered by pin 'GPIO4'"
            )
        );
        assert_eq!(exit, Some(1));
    }

    #[test]
    #[ignore = "gap emu#046: GPIO4 has no mode in"]
    fn demo_btn_after_rising_edge_on_gpio4() {
        // C3 (R4): GPIO4 high at t0 + 5 ms, low again 1 ms later: exactly one
        // "btn" line, after 5 ms.
        let (t0, events, _) = demo_run(&Gpio4::In {
            high: false,
            inputs: |t0| vec![(t0 + 5 * MS, 1), (t0 + 6 * MS, 0)],
        });
        let (from, to) = (t0 - BEFORE, t0 - BEFORE + RUN);
        let all = text(&events, from, to);
        assert_eq!(all.matches("btn\r\n").count(), 1, "{all:?}");
        assert_eq!(text(&events, from, t0 + 5 * MS), "tick 0\r\n");
        let btn = first_byte(&events, b'b', from);
        assert!(
            btn > t0 + 5 * MS && btn < t0 + 6 * MS,
            "btn at {btn} ps, t0 {t0} ps"
        );
        assert_eq!(all.replace("btn\r\n", ""), "tick 0\r\ntick 1\r\n");
    }

    #[test]
    #[ignore = "gap emu#046: GPIO4 has no mode in"]
    fn demo_falling_edge_on_gpio4_is_no_btn() {
        // C7 (R1): GPIO4 high from the start (before the firmware), low at
        // t0 + 5 ms: a falling edge only, no "btn".
        let (t0, events, _) = demo_run(&Gpio4::In {
            high: true,
            inputs: |t0| vec![(t0 + 5 * MS, 0)],
        });
        let (from, to) = (t0 - BEFORE, t0 - BEFORE + RUN);
        assert_eq!(text(&events, from, to), "tick 0\r\ntick 1\r\n");
    }
}
