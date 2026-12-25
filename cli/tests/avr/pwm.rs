// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Timer PWM of `atmega328p` as `pwm` messages (emu#009), and as edges from
//! the same timer model when the engine did not agree `pwm` (emu#070).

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

    /// Test firmware `cli/tests/avr/<name>.c`, built into its own folder
    /// (tests that run in parallel may build the same one).
    fn test_firmware(name: &str) -> (PathBuf, String) {
        static BUILDS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = BUILDS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("lohuwika-emu-{name}-{}-{n}", std::process::id()));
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

    // ------------------------------------------------ edge mode (emu#070)

    const EDGE_CAPS: [&str; 2] = ["sample", "uart"];

    /// Level changes of `pin` up to `end`, from its `edge` and `pwm`
    /// messages (DRAFT 9.5, 9.6): a message holds until the next one of the
    /// pin. Edges that keep the level are left out; the pin starts low.
    fn waveform(events: &[Message], pin: &str, end: u64) -> Vec<(u64, u8)> {
        let own: Vec<&Message> = events
            .iter()
            .filter(|message| match message {
                Message::Edge { pin: name, .. } => name == pin,
                Message::Pwm(pwm) => pwm.pin == pin,
                _ => false,
            })
            .collect();
        let t_of = |message: &Message| match message {
            Message::Edge { t, .. } => *t,
            Message::Pwm(pwm) => pwm.t,
            _ => unreachable!(),
        };
        let mut raw = Vec::new();
        for (i, message) in own.iter().enumerate() {
            let until = own
                .get(i + 1)
                .map_or(end + 1, |next| t_of(next))
                .min(end + 1);
            match message {
                Message::Edge { t, level, .. } => raw.push((*t, *level)),
                Message::Pwm(pwm) => {
                    let active = u8::from(pwm.polarity == Polarity::High);
                    if pwm.high_ps == 0 || pwm.high_ps >= pwm.period_ps {
                        let level = if pwm.high_ps == 0 { 1 - active } else { active };
                        raw.push((pwm.t, level));
                        continue;
                    }
                    let mut start = pwm.t;
                    while start < until {
                        raw.push((start, active));
                        if start + pwm.high_ps < until {
                            raw.push((start + pwm.high_ps, 1 - active));
                        }
                        start += pwm.period_ps;
                    }
                }
                _ => unreachable!(),
            }
        }
        let mut level = 0;
        raw.into_iter()
            .filter(|&(_, next)| {
                let change = next != level;
                level = next;
                change
            })
            .collect()
    }

    /// Every pin of `pins`: the waveform with `pwm` equals the edges
    /// without it (C4).
    fn same_waveform(with: &[Message], without: &[Message], pins: &[&str], end: u64) {
        for pin in pins {
            let seen = waveform(without, pin, end);
            assert_eq!(pin_edges(without, pin), seen, "{pin}: edges keep the level");
            assert_eq!(waveform(with, pin, end), seen, "{pin}");
        }
    }

    /// One channel of a [`Mode`]: pin, OCR value, COMnx1..0.
    struct Channel {
        pin: &'static str,
        ocr: u64,
        com: u64,
    }

    /// One firmware `pwm_mode.c`: timer, WGM mode, TOP, ticks per cycle
    /// (prescaler), the two channels.
    struct Mode {
        timer: u8,
        wgm: u8,
        top: u64,
        /// TOP is in ICR1 (else in OCRnA, or fixed).
        icr: bool,
        a: Channel,
        b: Channel,
    }

    /// Prescaler 8 (CS = 2) for every timer.
    const DIV: u64 = 8;

    impl Mode {
        fn fast(&self) -> bool {
            match self.timer {
                1 => matches!(self.wgm, 5..=7 | 14 | 15),
                _ => matches!(self.wgm, 3 | 7),
            }
        }

        /// TOP in OCRnA: channel A sets TOP, it is not a PWM.
        fn top_in_ocra(&self) -> bool {
            match self.timer {
                1 => matches!(self.wgm, 9 | 11 | 15),
                _ => matches!(self.wgm, 5 | 7),
            }
        }

        fn channels(&self) -> Vec<&Channel> {
            if self.top_in_ocra() {
                vec![&self.b]
            } else {
                vec![&self.a, &self.b]
            }
        }

        /// Period and active time in cycles, active high (datasheet 15.7,
        /// 16.9, 18.7): fast PWM (TOP + 1) * N, active (OCR + 1) * N, constant
        /// at OCR = TOP; phase correct and phase and frequency correct
        /// 2 * TOP * N, active 2 * OCR * N.
        fn expected(&self, channel: &Channel) -> (u64, u64, bool) {
            let active_high = channel.com == 2;
            if self.fast() {
                let period = (self.top + 1) * DIV;
                let high = if channel.ocr >= self.top {
                    period
                } else {
                    (channel.ocr + 1) * DIV
                };
                (period, high, active_high)
            } else {
                (
                    2 * self.top * DIV,
                    2 * channel.ocr.min(self.top) * DIV,
                    active_high,
                )
            }
        }

        /// Builds `pwm_mode.c` for this mode into `dir`.
        fn build(&self, dir: &Path) -> String {
            let name = format!("pwm_mode_t{}_m{}", self.timer, self.wgm);
            let out = dir.join(format!("{name}.elf"));
            let ocra = if self.top_in_ocra() {
                self.top
            } else {
                self.a.ocr
            };
            let coma = if self.top_in_ocra() { 0 } else { self.a.com };
            let mut defines = vec![
                format!("-DTIMER={}", self.timer),
                format!("-DWGM={}", self.wgm),
                "-DCS=2".to_string(),
                format!("-DOCRA={ocra}"),
                format!("-DOCRB={}", self.b.ocr),
                format!("-DCOMA={coma}"),
                format!("-DCOMB={}", self.b.com),
            ];
            if self.icr {
                defines.push(format!("-DICR={}", self.top));
            }
            let status =
                Command::new(root().join("downloads/avr/avr-gcc-15.2.0-x64-linux/bin/avr-gcc"))
                    .args(["-mmcu=atmega328p", "-Os"])
                    .args(&defines)
                    .arg("-o")
                    .arg(&out)
                    .arg(root().join("cli/tests/avr/pwm_mode.c"))
                    .status()
                    .unwrap();
            assert!(status.success(), "{name} does not build");
            out.display().to_string()
        }
    }

    fn ch(pin: &'static str, ocr: u64, com: u64) -> Channel {
        Channel { pin, ocr, com }
    }

    /// Every PWM mode of Timer0, 1 and 2, non-inverting (COM 2) and
    /// inverting (COM 3), OCR inside and at TOP.
    fn modes() -> Vec<Mode> {
        let mode = |timer, wgm, top, icr, a, b| Mode {
            timer,
            wgm,
            top,
            icr,
            a,
            b,
        };
        vec![
            mode(0, 3, 255, false, ch("PD6", 100, 2), ch("PD5", 200, 3)),
            mode(0, 1, 255, false, ch("PD6", 100, 2), ch("PD5", 255, 2)),
            mode(0, 7, 199, false, ch("PD6", 0, 0), ch("PD5", 49, 2)),
            mode(0, 5, 150, false, ch("PD6", 0, 0), ch("PD5", 30, 3)),
            mode(1, 1, 255, false, ch("PB1", 64, 2), ch("PB2", 200, 2)),
            mode(1, 2, 511, false, ch("PB1", 300, 2), ch("PB2", 511, 2)),
            mode(1, 3, 1023, false, ch("PB1", 1000, 3), ch("PB2", 10, 2)),
            mode(1, 5, 255, false, ch("PB1", 255, 2), ch("PB2", 0, 2)),
            mode(1, 6, 511, false, ch("PB1", 100, 2), ch("PB2", 400, 3)),
            mode(1, 7, 1023, false, ch("PB1", 700, 2), ch("PB2", 1023, 3)),
            mode(1, 8, 1000, true, ch("PB1", 250, 2), ch("PB2", 999, 3)),
            mode(1, 9, 800, false, ch("PB1", 0, 0), ch("PB2", 200, 2)),
            mode(1, 10, 500, true, ch("PB1", 100, 2), ch("PB2", 400, 3)),
            mode(1, 11, 600, false, ch("PB1", 0, 0), ch("PB2", 150, 2)),
            mode(1, 14, 999, true, ch("PB1", 499, 2), ch("PB2", 999, 2)),
            mode(1, 15, 399, false, ch("PB1", 0, 0), ch("PB2", 99, 3)),
            mode(2, 3, 255, false, ch("PB3", 10, 2), ch("PD3", 128, 2)),
            mode(2, 1, 255, false, ch("PB3", 50, 2), ch("PD3", 250, 3)),
            mode(2, 7, 99, false, ch("PB3", 0, 0), ch("PD3", 25, 2)),
            mode(2, 5, 99, false, ch("PB3", 0, 0), ch("PD3", 75, 3)),
        ]
    }

    /// Edges of one waveform with `period`, active for `high` cycles: every
    /// active edge `period` after the one before, every inactive edge `high`
    /// after its active edge, exact to 1 cycle (C2). Constant: one edge to
    /// the active level, or none.
    fn check_edges(
        seen: &[(u64, u8)],
        (period, high, active_high): (u64, u64, bool),
    ) -> Result<(), String> {
        let active = u8::from(active_high);
        if high == 0 || high >= period {
            let level = if high == 0 { 1 - active } else { active };
            let expected = if level == 1 { 1 } else { 0 };
            return if seen.len() == expected && seen.iter().all(|e| e.1 == 1) {
                Ok(())
            } else {
                Err(format!("constant {level}: {seen:?}"))
            };
        }
        let rises: Vec<usize> = (0..seen.len()).filter(|&i| seen[i].1 == active).collect();
        if rises.len() < 5 {
            return Err(format!("only {} periods: {seen:?}", rises.len()));
        }
        for pair in rises.windows(2) {
            let got = seen[pair[1]].0 - seen[pair[0]].0;
            if got.abs_diff(period * CYCLE) > CYCLE {
                return Err(format!(
                    "period {got} ps at {}, not {} cycles",
                    seen[pair[0]].0, period
                ));
            }
        }
        for &i in &rises {
            if let Some(next) = seen.get(i + 1) {
                let got = next.0 - seen[i].0;
                if got.abs_diff(high * CYCLE) > CYCLE {
                    return Err(format!(
                        "active {got} ps at {}, not {high} cycles",
                        seen[i].0
                    ));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn every_mode_without_pwm_has_the_datasheet_waveform() {
        // C2, C4 (R2, R3, R5): one firmware per mode, with and without `pwm`.
        let dir = std::env::temp_dir().join(format!("lohuwika-emu-070-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let end = 8 * MS;
        let mut failed = Vec::new();
        for mode in modes() {
            let elf = mode.build(&dir);
            let channels = mode.channels();
            let pins: Vec<(&str, &str)> = channels.iter().map(|c| (c.pin, "out")).collect();
            let with = events(&elf, &CAPS, &pins, end);
            let without = events(&elf, &EDGE_CAPS, &pins, end);
            assert!(pwms(&without, "PB1").is_empty() && pwms(&without, "PD3").is_empty());
            let names: Vec<&str> = channels.iter().map(|c| c.pin).collect();
            same_waveform(&with, &without, &names, end);
            for channel in channels {
                let (period, high, active_high) = mode.expected(channel);
                let polarity = if active_high {
                    Polarity::High
                } else {
                    Polarity::Low
                };
                let reported = pwms(&with, channel.pin);
                let shape: Vec<(u64, u64, Polarity)> =
                    reported.iter().map(|p| (p.1, p.2, p.3)).collect();
                let label = format!("timer{} mode {} {}", mode.timer, mode.wgm, channel.pin);
                if shape != [(period * CYCLE, high * CYCLE, polarity)] {
                    failed.push(format!("{label}: pwm {shape:?}"));
                }
                if let Err(text) =
                    check_edges(&pin_edges(&without, channel.pin), mode.expected(channel))
                {
                    failed.push(format!("{label}: {text}"));
                }
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
        assert!(failed.is_empty(), "{failed:#?}");
    }

    #[test]
    fn a_wrong_waveform_is_found() {
        // C5: one cycle more active time in a copy of the `pwm` gives
        // another waveform; so does another period.
        let end = 10 * MS;
        let hex = firmware("pwm.hex");
        let pins = [("PD6", "out")];
        let with = events(&hex, &CAPS, &pins, end);
        let without = events(&hex, &EDGE_CAPS, &pins, end);
        same_waveform(&with, &without, &["PD6"], end);
        for change in [(0, CYCLE), (CYCLE, 0)] {
            let wrong: Vec<Message> = with
                .iter()
                .map(|message| match message {
                    Message::Pwm(pwm) => {
                        let mut pwm = pwm.clone();
                        pwm.period_ps += change.0;
                        pwm.high_ps += change.1;
                        Message::Pwm(pwm)
                    }
                    other => other.clone(),
                })
                .collect();
            assert_ne!(waveform(&wrong, "PD6", end), pin_edges(&without, "PD6"));
        }
        // A wrong period or active time also fails the datasheet check.
        let seen = pin_edges(&without, "PD6");
        assert_eq!(check_edges(&seen, (256 * 64, 65 * 64, true)), Ok(()));
        assert!(check_edges(&seen, (256 * 64, 65 * 64 + 2, true)).is_err());
        assert!(check_edges(&seen, (256 * 64 + 2, 65 * 64, true)).is_err());
        assert!(check_edges(&seen, (256 * 64, 65 * 64, false)).is_err());
    }

    #[test]
    fn ocr_at_top_without_pwm_stays_high() {
        // C1 (R1): OCR0A 0 (one tick high), then 255 from the next BOTTOM.
        let (dir, elf) = test_firmware("pwm_duty");
        let end = 10 * MS;
        let pins = [("PD6", "out")];
        let with = events(&elf, &CAPS, &pins, end);
        let without = events(&elf, &EDGE_CAPS, &pins, end);
        std::fs::remove_dir_all(dir).unwrap();
        let seen = pin_edges(&without, "PD6");
        let start = seen[0].0;
        assert_eq!(
            seen,
            [
                (start, 1),
                (start + 4_000_000, 0),
                (start + PERIOD, 1),
                (start + PERIOD + 4_000_000, 0),
                (start + 2 * PERIOD, 1),
                (start + 2 * PERIOD + 4_000_000, 0),
                (start + 3 * PERIOD, 1),
            ]
        );
        same_waveform(&with, &without, &["PD6"], end);
    }

    #[test]
    fn port_write_does_not_reach_a_timer_pin() {
        // C3 (R4): Timer1 stopped while PB1 is high, then a write of PORTB
        // (PB0 low). PB1 stays high until TCCR1A = 0 gives it to PORTB.
        let (dir, elf) = test_firmware("pwm_modes");
        let pins = ["PB0", "PB1", "PB2", "PD3", "PD6"].map(|pin| (pin, "out"));
        let end = 50 * MS;
        let with = events(&elf, &CAPS, &pins, end);
        let without = events(&elf, &EDGE_CAPS, &pins, end);
        std::fs::remove_dir_all(dir).unwrap();
        let write = pin_edges(&without, "PB0")
            .iter()
            .find(|(_, level)| *level == 0)
            .map(|(t, _)| *t)
            .unwrap();
        let pb1 = pin_edges(&without, "PB1");
        assert!(pb1.iter().all(|(t, _)| *t != write), "{write} {pb1:?}");
        let (last, level) = *pb1.last().unwrap();
        assert_eq!(level, 0);
        assert!(
            last > write + MS && last < write + 2 * MS,
            "{write} {pb1:?}"
        );
        // Every pin, with changes of OCR, polarity and stops (C4).
        same_waveform(&with, &without, &["PB0", "PB1", "PB2", "PD3", "PD6"], end);
    }
}
