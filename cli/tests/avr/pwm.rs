// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Timer PWM of `atmega328p` as `pwm` messages (emu#009).

mod speed_medium {
    use super::super::speed_medium::build_test_firmware;
    use super::super::*;
    use lohuwika_emu_bridge::protocol::{Polarity, Pwm};

    const PERIOD: u64 = 1_024_000_000;
    const HIGH: u64 = 260_000_000;
    const CAPS: [&str; 3] = ["pwm", "sample", "uart"];

    /// Messages of `firmware` up to `end`, engine capabilities `caps`.
    fn events(firmware: &str, caps: &[&str], pins: &[(&str, &str)], end: u64) -> Vec<Message> {
        let (child, mut client) = serve_with(firmware, caps);
        client.pinmap_modes("atmega328p", pins);
        // Up to 19532 steps: without the 100 ms check after each.
        client.no_drain();
        let events = run_until(&mut client, end);
        close(client, child);
        events
    }

    /// `pwm` messages of `pin` as (`t`, `period_ps`, `high_ps`, `polarity`).
    fn pwms(events: &[Message], pin: &str) -> Vec<(u64, u64, u64, Polarity)> {
        events
            .iter()
            .filter_map(|message| match message {
                Message::Pwm(pwm) if pwm.pin == pin => {
                    Some((pwm.t, pwm.period_ps, pwm.high_ps, pwm.polarity))
                }
                _ => None,
            })
            .collect()
    }

    /// Edges (`t`, `level`) of `pin`.
    fn pin_edges(events: &[Message], pin: &str) -> Vec<(u64, u8)> {
        edges(events)
            .into_iter()
            .filter(|(_, name, _)| name == pin)
            .map(|(t, _, level)| (t, level))
            .collect()
    }

    /// Edges up to `end` of one active high `pwm` (DRAFT 9.6).
    fn rebuilt(pwm: &Pwm, end: u64) -> Vec<(u64, u8)> {
        (0..)
            .map(|k| pwm.t + k * pwm.period_ps)
            .flat_map(|start| [(start, 1), (start + pwm.high_ps, 0)])
            .take_while(|(t, _)| *t <= end)
            .collect()
    }

    /// Test firmware `cli/tests/avr/<name>.c`, built.
    fn test_firmware(name: &str) -> (PathBuf, String) {
        let dir = std::env::temp_dir().join(format!("lohuwika-emu-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let elf = build_test_firmware(name, &dir);
        (dir, elf)
    }

    /// stderr of `pwm.hex` without agreed `pwm` after three steps to `end`.
    fn notice_run(end: u64, options: &[&str]) -> String {
        let hex = firmware("pwm.hex");
        let mut args = vec!["serve", "--target", "atmega328p", "--firmware", &hex];
        args.extend(["--encoding", "json"]);
        args.extend(options);
        let mut child = spawn_in(&root(), &args);
        let spec = common::read_listening(&mut child).unwrap();
        let mut client = Client::connect(&spec, Encoding::Json);
        client.hello_with(&["sample", "uart"]);
        client.pinmap_modes("atmega328p", &[("PD6", "out")]);
        for _ in 0..3 {
            client.advance(end).unwrap();
        }
        close(client, child)
    }

    #[test]
    fn example_is_one_message_and_the_same_waveform() {
        // C2, C3, C4, C5, C9
        let end = 10_000 * MS;
        let hex = firmware("pwm.hex");
        let pins = [("PD6", "out")];
        let with = events(&hex, &CAPS, &pins, end);
        let [Message::Pwm(pwm)] = with.as_slice() else {
            panic!("expected exactly one pwm message: {with:?}");
        };
        assert_eq!(
            (pwm.channel.as_str(), pwm.pin.as_str(), pwm.polarity),
            ("timer0_a", "PD6", Polarity::High)
        );
        assert_eq!((pwm.period_ps, pwm.high_ps), (PERIOD, HIGH));
        assert_eq!(with, events(&hex, &CAPS, &pins, end), "second run differs");

        let without = events(&hex, &["sample", "uart"], &pins, end);
        assert!(pwms(&without, "PD6").is_empty());
        let seen = pin_edges(&without, "PD6");
        assert_eq!(seen.len(), 19_532);
        assert_eq!(rebuilt(pwm, end), seen);
        // One timer tick (64 cycles) more high time is seen.
        let mut wrong = pwm.clone();
        wrong.high_ps += 64 * CYCLE;
        assert_ne!(rebuilt(&wrong, end), seen);
    }

    #[test]
    fn duty_of_one_tick_then_constant_high() {
        // C10: OCR0A 0, then 255; the new value counts from the next BOTTOM.
        let (dir, elf) = test_firmware("pwm_duty");
        let seen = events(&elf, &CAPS, &[("PD6", "out")], 10 * MS);
        std::fs::remove_dir_all(dir).unwrap();
        let pwm = pwms(&seen, "PD6");
        assert_eq!(seen.len(), 2, "{seen:?}");
        let start = pwm[0].0;
        assert_eq!(pwm[0], (start, PERIOD, 4_000_000, Polarity::High));
        assert_eq!(pwm[1], (start + 3 * PERIOD, PERIOD, PERIOD, Polarity::High));
    }

    #[test]
    fn modes_polarity_change_and_stop() {
        let (dir, elf) = test_firmware("pwm_modes");
        let pins = ["PB0", "PB1", "PB2", "PD3", "PD6"].map(|pin| (pin, "out"));
        let seen = events(&elf, &CAPS, &pins, 50 * MS);
        let without = events(&elf, &["uart"], &pins, 50 * MS);
        std::fs::remove_dir_all(dir).unwrap();
        // PB0 rises 3 cycles (sbi, ldi or sts) before a timer starts.
        let starts: Vec<u64> = pin_edges(&seen, "PB0")
            .iter()
            .filter(|(_, level)| *level == 1)
            .map(|(t, _)| *t)
            .collect();
        assert_eq!(starts.len(), 3, "{seen:?}");

        // Timer1 mode 14, TOP ICR1: 40000 and 3000, then 4000 ticks of 8 cycles.
        let pwm = pwms(&seen, "PB1");
        let period = 20 * MS;
        let first = pwm[0].0;
        assert!(first - starts[0] <= 4 * CYCLE, "{first} {starts:?}");
        assert_eq!(
            pwm,
            [
                (first, period, 1_500_000_000, Polarity::High),
                (first + 2 * period, period, 2 * MS, Polarity::High),
            ]
        );
        // Clock off 1 ms after the rise: stays high until the pin is PORTB (0).
        let stop = pin_edges(&seen, "PB1");
        assert_eq!(stop.len(), 2, "{stop:?}");
        assert_eq!((stop[0].1, stop[1].1), (1, 0));
        assert!(stop[0].0 > first + 2 * period && stop[0].0 < first + 2 * period + 2 * MS);
        assert!(stop[1].0 - stop[0].0 > MS, "{stop:?}");

        // Timer1 mode 1, phase correct: 510 ticks, active around BOTTOM, first
        // after 510 - 64 ticks. OCR1B = 32 counts from TOP: 255 - 32 ticks later.
        let tick = 8 * CYCLE;
        let period = 510 * tick;
        let pwm = pwms(&seen, "PB2");
        assert_eq!(pwm.len(), 2, "{pwm:?}");
        let base = pwm[0].0 - (510 - 64) * tick;
        assert!(base - starts[1] <= 4 * CYCLE, "{base} {starts:?}");
        assert_eq!((pwm[0].1, pwm[0].2), (period, 128 * tick));
        let top = pwm[1].0 - (255 - 32) * tick;
        assert_eq!((top - base) % period, 255 * tick);
        assert_eq!(pwm[1], (pwm[1].0, period, 64 * tick, Polarity::High));
        // The old waveform ends at that TOP, before its next rise.
        assert_eq!(pin_edges(&seen, "PB2")[0], (top, 0));

        // Timer2 inverting: 100 of 256 ticks low.
        let pwm = pwms(&seen, "PD3");
        assert_eq!(pwm, [(pwm[0].0, 256 * tick, 100 * tick, Polarity::Low)]);
        assert!(pwm[0].0 - starts[2] <= 4 * CYCLE);
        // PORTD set, then back to it at the end.
        let levels: Vec<u8> = pin_edges(&seen, "PD3").iter().map(|e| e.1).collect();
        assert_eq!(levels, [1, 1]);

        // Timer0 CTC toggling: edges as without `pwm`, no `pwm` message.
        assert!(pwms(&seen, "PD6").is_empty());
        let toggles = pin_edges(&seen, "PD6");
        assert!(toggles.len() > 50, "{}", toggles.len());
        assert_eq!(toggles, pin_edges(&without, "PD6"));
        assert!(without.iter().all(|m| !matches!(m, Message::Pwm(_))));
    }

    #[test]
    fn long_edge_run_gives_the_notice_once() {
        // C6, C7, C8
        let notice = "notice EMU035: pin PD6 sends PWM edge by edge (976.5625 Hz, about 195312 \
                      edges in this horizon); the engine capability 'pwm' would be faster\n";
        assert_eq!(notice_run(100_000 * MS, &[]), notice);
        assert_eq!(notice_run(10_000 * MS, &[]), "");
        assert_eq!(notice_run(100_000 * MS, &["--pwm-notice-edges", "0"]), "");
        // The limit itself is not "more than".
        let limit = |n: &str| notice_run(100_000 * MS, &["--pwm-notice-edges", n]);
        assert_eq!(limit("195312"), "");
        assert_eq!(limit("195311"), notice);
    }

    #[test]
    fn bad_notice_option_is_rejected() {
        let hex = firmware("pwm.hex");
        let run = |target: &str, n: &str| {
            let args = [
                "serve",
                "--target",
                target,
                "--firmware",
                &hex,
                "--pwm-notice-edges",
                n,
            ];
            finish(spawn_in(&root(), &args))
        };
        for (target, n, text) in [
            (
                "atmega328p",
                "many",
                "error EMU006: invalid value 'many' for '--pwm-notice-edges'; see 'lohuwika-emu --help'\n",
            ),
            (
                "esp32",
                "5",
                "error EMU006: '--pwm-notice-edges' is for target atmega328p, not 'esp32'; \
                 see 'lohuwika-emu --help'\n",
            ),
        ] {
            let (code, _, stderr) = run(target, n);
            assert_eq!(code, Some(2));
            assert_eq!(stderr, text);
        }
    }
}
