// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#046 on the `esp32` and `esp32s3` targets: every GPIO is an input.
//! Module of `esp32.rs` (CI job `emulators`). Firmware
//! `examples/<chip>/gpio_in` (source `examples/components/lohuwika_gpio_in`):
//! six input pins, one per interrupt type (rising, falling, any edge, high
//! level, rising on a pin of bank 1, none); each interrupt prints
//! `irq <gpio> <level> <mask>` on UART0, mask bit i = level of pin i read
//! after the interrupt (hex).

mod speed_medium {
    use std::process::Child;

    use crate::client::Client;
    use crate::common::{finish, read_listening, spawn_in};
    use lohuwika_emu_bridge::protocol::{Encoding, Message};

    const MS: u64 = 1_000_000_000;
    const PS_PER_S: u64 = 1_000_000_000_000;
    /// ROM, bootloader and ESP-IDF start: about 32 ms (`esp32.rs`).
    const BOOT: u64 = 40 * MS;
    /// Inputs 2 ms apart; each line must start within 1 ms of its edge.
    const GAP: u64 = 2 * MS;

    struct Chip {
        id: &'static str,
        /// UART0 TX.
        tx: &'static str,
        /// Pin index 0 to 5 of `lohuwika_gpio_in.h`.
        pins: [&'static str; 6],
    }

    const ESP32: Chip = Chip {
        id: "esp32",
        tx: "GPIO1",
        pins: ["GPIO4", "GPIO5", "GPIO18", "GPIO19", "GPIO36", "GPIO21"],
    };
    const ESP32S3: Chip = Chip {
        id: "esp32s3",
        tx: "GPIO43",
        pins: ["GPIO4", "GPIO5", "GPIO6", "GPIO7", "GPIO40", "GPIO8"],
    };

    fn serve(chip: &Chip) -> (Child, Client) {
        let firmware = format!("downloads/examples/{}/gpio_in.bin", chip.id);
        let mut child = spawn_in(
            &crate::root(),
            &[
                "serve",
                "--target",
                chip.id,
                "--firmware",
                &firmware,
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
        let mut pins = vec![(chip.tx, "out")];
        pins.extend(chip.pins.iter().map(|pin| (*pin, "in")));
        client.pinmap_modes(chip.id, &pins);
        (child, client)
    }

    /// UART0 bytes with the start time of each byte.
    fn bytes(events: &[Message]) -> Vec<(u64, u8)> {
        let mut out = Vec::new();
        for message in events {
            if let Message::Uart(uart) = message {
                let frame = 10 * PS_PER_S / uart.baud.max(1);
                for (i, byte) in uart.data.iter().enumerate() {
                    out.push((uart.t + i as u64 * frame, *byte));
                }
            }
        }
        out
    }

    /// Lines from `from` on (without `\r`), with the time of their first byte.
    fn lines(events: &[Message], from: u64) -> Vec<(u64, String)> {
        let mut out: Vec<(u64, String)> = Vec::new();
        let mut open = false;
        for (t, byte) in bytes(events).into_iter().filter(|(t, _)| *t >= from) {
            if byte == b'\r' {
                continue;
            }
            if byte == b'\n' {
                open = false;
                continue;
            }
            if !open {
                out.push((t, String::new()));
                open = true;
            }
            if let Some(last) = out.last_mut() {
                last.1.push(char::from(byte));
            }
        }
        out
    }

    /// Runs to `end` in horizons of at most `step`.
    fn run(client: &mut Client, end: u64, step: u64, events: &mut Vec<Message>) {
        while client.accepted_time() < end {
            let until = (client.accepted_time() + step).min(end);
            for message in client.advance(until).unwrap() {
                if !matches!(message, Message::Stopped { .. }) {
                    events.push(message);
                }
            }
        }
    }

    /// Boots until "gpio_in ready" (after `early` inputs); then sends
    /// `inputs` (pin index, level) `GAP` apart from the next whole ms and
    /// runs 10 ms past the last. Returns the time of the first input, the
    /// lines from then on and stderr. No `irq` line before the first input.
    fn session(
        chip: &Chip,
        early: &[(u64, usize, u8)],
        inputs: &[(usize, u8)],
    ) -> (u64, Vec<(u64, String)>, String) {
        let (child, mut client) = serve(chip);
        for (t, index, level) in early {
            client.send(&Message::Edge {
                t: *t,
                pin: chip.pins[*index].to_string(),
                level: *level,
            });
        }
        let mut events = Vec::new();
        run(&mut client, BOOT, BOOT, &mut events);
        while !lines(&events, 0).iter().any(|(_, l)| l == "gpio_in ready") {
            assert!(
                client.accepted_time() < 400 * MS,
                "{}: no ready line: {events:?}",
                chip.id
            );
            let end = client.accepted_time() + 5 * MS;
            run(&mut client, end, 5 * MS, &mut events);
        }
        let first = (client.accepted_time() / MS + 1) * MS;
        for (i, (index, level)) in inputs.iter().enumerate() {
            // Inputs may not lie past the next `advance` (P0007): send each
            // once the run reached its time.
            let t = first + i as u64 * GAP;
            run(&mut client, t, 5 * MS, &mut events);
            client.send(&Message::Edge {
                t,
                pin: chip.pins[*index].to_string(),
                level: *level,
            });
        }
        let end = first + inputs.len() as u64 * GAP + 10 * MS;
        run(&mut client, end, 5 * MS, &mut events);
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{}: {stderr}", chip.id);
        let all = lines(&events, 0);
        assert!(
            all.iter()
                .all(|(t, l)| *t >= first || !l.starts_with("irq")),
            "{}: interrupt before the inputs: {all:?}",
            chip.id
        );
        (first, lines(&events, first), stderr)
    }

    /// GPIO number of pin index `index`.
    fn gpio(chip: &Chip, index: usize) -> &'static str {
        &chip.pins[index]["GPIO".len()..]
    }

    /// Every interrupt type: (input index into `inputs`, expected line)
    /// for the lines that must come; the other inputs give none.
    fn interrupt_types(chip: &Chip) {
        let inputs = [
            (0, 1), // 0: rising on the rising pin: line
            (0, 0), // 1: falling there: none
            (1, 1), // 2: rising on the falling pin: none
            (1, 0), // 3: falling there: line
            (2, 1), // 4: any edge: line
            (2, 0), // 5: any edge: line
            (5, 1), // 6: pin without interrupt: none, mask bit 5
            (4, 1), // 7: rising on bank 1: line
            (3, 1), // 8: high level: one line (the ISR disables it)
        ];
        let (first, got, stderr) = session(chip, &[], &inputs);
        let g = |index| gpio(chip, index);
        let want = [
            (0, format!("irq {} 1 01", g(0))),
            (3, format!("irq {} 0 00", g(1))),
            (4, format!("irq {} 1 04", g(2))),
            (5, format!("irq {} 0 00", g(2))),
            (7, format!("irq {} 1 30", g(4))),
            (8, format!("irq {} 1 38", g(3))),
        ];
        let texts: Vec<&str> = got.iter().map(|(_, l)| l.as_str()).collect();
        let want_texts: Vec<&str> = want.iter().map(|(_, l)| l.as_str()).collect();
        assert_eq!(texts, want_texts, "{}: {got:?}\n{stderr}", chip.id);
        for ((t, line), (input, _)) in got.iter().zip(want) {
            let edge = first + input * GAP;
            assert!(
                *t > edge && *t < edge + MS,
                "{}: '{line}' at {t} ps, edge at {edge} ps",
                chip.id
            );
        }
    }

    #[test]
    fn esp32_inputs_reach_gpio_in_and_interrupts() {
        // C1 (R1, positive and negative): esp32, every interrupt type.
        interrupt_types(&ESP32);
    }

    #[test]
    fn esp32s3_inputs_reach_gpio_in_and_interrupts() {
        // C1 (R1, positive and negative): esp32s3, every interrupt type.
        interrupt_types(&ESP32S3);
    }

    /// GPIO4 high at 1 ms (in the ROM, before the setup): no interrupt at
    /// the setup, none at the falling edge, one at the next rising edge.
    fn level_before_setup(chip: &Chip) {
        let (first, got, stderr) = session(chip, &[(MS, 0, 1)], &[(0, 0), (0, 1)]);
        let texts: Vec<&str> = got.iter().map(|(_, l)| l.as_str()).collect();
        assert_eq!(
            texts,
            [format!("irq {} 1 01", gpio(chip, 0))],
            "{}: {got:?}\n{stderr}",
            chip.id
        );
        assert!(got[0].0 > first + GAP, "{}: {got:?}", chip.id);
    }

    #[test]
    fn esp32_level_before_the_setup_is_no_edge() {
        // C2 (negative): esp32.
        level_before_setup(&ESP32);
    }

    #[test]
    fn esp32s3_level_before_the_setup_is_no_edge() {
        // C2 (negative): esp32s3.
        level_before_setup(&ESP32S3);
    }
}
