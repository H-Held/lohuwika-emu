// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#063 on the `esp32s3` target: light and deep sleep of real firmware
//! (`examples/esp32s3/sleep`). It sleeps twice 50 ms (timer), until GPIO4 is
//! high, then 100 ms deep (timer) and boots again.

mod speed_medium {
    use std::process::Child;
    use std::time::{Duration, Instant};

    use crate::client::Client;
    use crate::common::{finish, read_listening, spawn_in};
    use lohuwika_emu_bridge::protocol::{Encoding, Message};

    const US: u64 = 1_000_000;
    const MS: u64 = 1_000_000_000;
    const CHUNK: u64 = 10 * MS;

    struct Run {
        child: Child,
        client: Client,
        /// `cpu` states: time, state.
        states: Vec<(u64, String)>,
        /// `cpu` messages with a clock: time, `clock_hz`.
        clocks: Vec<(u64, u64)>,
        text: String,
        /// UART0 messages: time, bytes.
        bytes: Vec<(u64, Vec<u8>)>,
        /// Longest horizon.
        chunk: u64,
    }

    impl Run {
        fn new(capabilities: &[&str]) -> Self {
            let firmware = "downloads/examples/esp32s3/sleep.bin";
            let mut args = vec!["serve", "--target", "esp32s3", "--firmware", firmware];
            args.extend(["--encoding", "json"]);
            let mut child = spawn_in(&crate::root(), &args);
            let Ok(spec) = read_listening(&mut child) else {
                let (code, _, stderr) = finish(child);
                panic!("serve did not start (exit {code:?}): {stderr}");
            };
            let mut client = Client::connect(&spec, Encoding::Json);
            client.no_drain();
            client.hello_with(capabilities);
            let pins = [
                ("GPIO43", "out"),
                ("GPIO4", "in"),
                ("GPIO5", "in"),
                ("EN", "in"),
            ];
            client.pinmap_modes("esp32s3", &pins);
            Self {
                child,
                client,
                states: Vec::new(),
                clocks: Vec::new(),
                text: String::new(),
                bytes: Vec::new(),
                chunk: CHUNK,
            }
        }

        fn now(&self) -> u64 {
            self.client.accepted_time()
        }

        fn input(&mut self, pin: &str, level: u8) -> u64 {
            let t = self.now();
            let pin = pin.to_string();
            self.client.send(&Message::Edge { t, pin, level });
            t
        }

        fn step(&mut self, end: u64) {
            let until = (self.now() + self.chunk).min(end);
            for message in self.client.advance(until).unwrap() {
                match message {
                    Message::Uart(uart) => {
                        self.text.push_str(&String::from_utf8_lossy(&uart.data));
                        self.bytes.push((uart.t, uart.data));
                    }
                    Message::Power(p) if p.domain == "cpu" => {
                        if let Some(hz) = p.clock_hz {
                            self.clocks.push((p.t, hz));
                        }
                        self.states.push((p.t, p.state));
                    }
                    Message::Power(p) => panic!("unexpected {p:?}"),
                    _ => {}
                }
            }
        }

        fn run_to(&mut self, end: u64) {
            while self.now() < end {
                self.step(end);
            }
        }

        /// Runs until `text` was printed, at most `limit` longer.
        fn until_text(&mut self, text: &str, limit: u64) {
            let end = self.now() + limit;
            while self.now() < end && !self.text.contains(text) {
                self.step(end);
            }
            assert!(self.text.contains(text), "no {text:?}: {:?}", self.text);
        }

        /// Times of the `n`-th `state` and of the state after it (`active`).
        fn sleep(&self, state: &str, n: usize) -> (u64, u64) {
            let found = self.states.iter().enumerate().filter(|(_, s)| s.1 == state);
            let (index, start) = found.clone().nth(n).unwrap_or_else(|| {
                panic!("no {state} {n}: {:?}", self.states);
            });
            let end = &self.states[index + 1];
            assert_eq!(end.1, "active", "{:?}", self.states);
            (start.0, end.0)
        }

        fn count(&self, state: &str) -> usize {
            self.states.iter().filter(|s| s.1 == state).count()
        }

        fn close(mut self) -> String {
            self.client.bye();
            let (code, _, stderr) = finish(self.child);
            assert_eq!(code, Some(0), "{stderr}");
            self.text
        }
    }

    /// `us=` of the firmware line that starts with `name`.
    fn slept_us(text: &str, name: &str) -> u64 {
        let line = text.lines().find(|line| line.starts_with(name)).unwrap();
        line.split("us=").nth(1).unwrap().trim().parse().unwrap()
    }

    /// `time` is `wanted` within 1 %.
    fn assert_1_percent(time: u64, wanted: u64) {
        assert!(time.abs_diff(wanted) <= wanted / 100, "{time} {wanted}");
    }

    /// Runs until the firmware sleeps in the light sleep that GPIO4 ends.
    fn until_gpio_sleep(run: &mut Run) {
        run.until_text("again err=0 cause=4", 300 * MS);
        run.run_to(run.now() + 5 * MS);
        assert_eq!(run.count("light_sleep"), 3, "{:?}", run.states);
        assert_eq!(run.states.last().unwrap().1, "light_sleep");
    }

    #[test]
    fn light_sleep_with_timer_lasts_the_set_time() {
        // C1: the second sleep, ESP-IDF knows its wake-up time then.
        // Test-Change TC-063-2: the first sleep ("timer") moved to
        // gap_first_light_sleep_lasts_the_set_time (emu#091).
        let mut run = Run::new(&["power", "uart"]);
        until_gpio_sleep(&mut run);
        let (start, end) = run.sleep("light_sleep", 1);
        assert_1_percent(end - start, 50 * MS);
        let text = run.close();
        assert!(text.contains("timer err=0 cause=4 "), "{text:?}");
        let name = "again err=0 cause=4 ";
        assert!(text.contains(name), "{text:?}");
        assert_1_percent(slept_us(&text, name) * US, 50 * MS);
    }

    #[test]
    fn gap_first_light_sleep_lasts_the_set_time() {
        // Same check as before TC-063-2: esp_timer sees 50 ms within 1 %
        // also in the first sleep, before ESP-IDF measured its wake-up time.
        // emu#091 removed the skip of TC-063-2.
        let mut run = Run::new(&["power", "uart"]);
        until_gpio_sleep(&mut run);
        let text = run.close();
        let name = "timer err=0 cause=4 ";
        assert!(text.contains(name), "{text:?}");
        assert_1_percent(slept_us(&text, name) * US, 50 * MS);
    }

    /// Clocks of the `cpu` messages from `start` to before `end`.
    fn clocks_between(run: &Run, start: u64, end: u64) -> Vec<u64> {
        let inside = run.clocks.iter().filter(|(t, _)| (start..end).contains(t));
        inside.map(|(_, hz)| *hz).collect()
    }

    #[test]
    fn light_sleep_keeps_the_cpu_clock() {
        // emu#094 C1: before a light sleep ESP-IDF saves the clock and
        // switches to the crystal (40 MHz); after the wake-up it sets the
        // saved clock again. Before the first and the second sleep the
        // firmware runs at 160 MHz, not at the 80 MHz reset value.
        let mut run = Run::new(&["power", "uart"]);
        until_gpio_sleep(&mut run);
        let (start, end) = run.sleep("light_sleep", 0);
        let (next, _) = run.sleep("light_sleep", 1);
        for clocks in [
            clocks_between(&run, 0, start),
            clocks_between(&run, end, next),
        ] {
            let last_two = clocks.iter().rev().take(2).collect::<Vec<_>>();
            assert_eq!(last_two, [&40_000_000, &160_000_000], "{:?}", run.clocks);
        }
        run.close();
    }

    #[test]
    fn gpio_level_ends_a_light_sleep() {
        // C2: no wake-up before the edge; after it the CPU waits for the
        // clocks: 34 + 4 + 4 cycles of 136 kHz (309 us), then 133 us for the
        // RTC state machine (emu#091). Test-Change TC-091-1: was 300 to 320 us.
        let mut run = Run::new(&["power", "uart"]);
        until_gpio_sleep(&mut run);
        run.run_to(run.now() + 10 * MS);
        assert_eq!(run.states.last().unwrap().1, "light_sleep");
        let edge = run.input("GPIO4", 1);
        run.until_text("gpio err=0 cause=7 ", 50 * MS);
        let (_, end) = run.sleep("light_sleep", 2);
        assert!(
            (edge + 433 * US..edge + 453 * US).contains(&end),
            "{edge} {end}"
        );
        run.close();
    }

    #[test]
    fn active_wakeup_level_rejects_the_light_sleep() {
        // Negative: GPIO4 is high before the call: ESP_ERR_SLEEP_REJECT
        // (ESP_ERR_INVALID_STATE, 0x103), no third light sleep.
        let mut run = Run::new(&["power", "uart"]);
        run.input("GPIO4", 1);
        run.until_text("gpio err=259 ", 300 * MS);
        run.until_text("deep\r\n", 20 * MS);
        assert_eq!(run.count("light_sleep"), 2, "{:?}", run.states);
        run.close();
    }

    #[test]
    fn deep_sleep_boots_again_with_rtc_memory_kept() {
        // C3: 100 ms, reset cause 5, wake-up cause 4 (timer), second boot.
        let mut run = Run::new(&["power", "uart"]);
        run.input("GPIO4", 1);
        run.until_text("boot 2 ", 600 * MS);
        let (start, end) = run.sleep("deep_sleep", 0);
        assert_1_percent(end - start, 100 * MS);
        run.run_to(run.now() + 50 * MS);
        assert_eq!(run.count("deep_sleep"), 1, "{:?}", run.states);
        let text = run.close();
        let (before, after) = text.split_once("deep\r\n").unwrap();
        assert!(before.contains("rst:0x1 (POWERON)"), "{before:?}");
        assert!(before.contains("boot 1 cause=0\r\n"), "{before:?}");
        assert!(after.contains("rst:0x5 (DSLEEP)"), "{after:?}");
        assert!(after.contains("boot 2 cause=4\r\n"), "{after:?}");
    }

    #[test]
    fn one_second_of_light_sleep_is_not_slower_than_idle() {
        // C4: wall time of 1 s asleep and of 1 s idle after the last boot.
        let mut run = Run::new(&["power", "uart"]);
        until_gpio_sleep(&mut run);
        let wall = |run: &mut Run| -> Duration {
            let start = Instant::now();
            run.run_to(run.now() + 1_000 * MS);
            start.elapsed()
        };
        let asleep = wall(&mut run);
        assert_eq!(run.states.last().unwrap().1, "light_sleep");
        run.input("GPIO4", 1);
        run.until_text("boot 2 cause=4", 400 * MS);
        let idle = wall(&mut run);
        println!("wall time of 1 s: asleep {asleep:?}, idle {idle:?}");
        assert!(asleep <= idle, "{asleep:?} {idle:?}");
        run.close();
    }

    #[test]
    fn engine_without_power_gets_the_same_text() {
        // C5: the sleep works, no `power` message. Every byte at the same
        // time, also with another step size.
        let bytes = |capabilities: &[&str], chunk: u64| {
            let mut run = Run::new(capabilities);
            run.chunk = chunk;
            run.input("GPIO4", 1);
            run.run_to(450 * MS);
            let (bytes, states) = (std::mem::take(&mut run.bytes), run.states.len());
            assert!(run.close().ends_with("boot 2 cause=4\r\n"));
            (bytes, states)
        };
        let (with, states) = bytes(&["power", "uart"], CHUNK);
        assert!(states > 0);
        assert_eq!(bytes(&["uart"], CHUNK), (with.clone(), 0));
        assert_eq!(bytes(&["uart"], 1_300 * US), (with, 0));
    }

    #[test]
    fn deep_sleep_without_a_source_lasts_until_the_end() {
        let mut run = Run::new(&["power", "uart"]);
        run.input("GPIO5", 1);
        run.until_text("no wake-up source\r\n", 100 * MS);
        run.run_to(run.now() + 2_000 * MS);
        assert_eq!(run.states.last().unwrap().1, "deep_sleep");
        let text = run.close();
        assert!(text.ends_with("no wake-up source\r\n"), "{text:?}");
    }

    #[test]
    fn en_pulse_in_a_sleep_is_a_power_on() {
        // Light sleep, then deep sleep without a source: `EN` low and high
        // starts the chip as at power-on, the RTC memory is lost.
        let mut run = Run::new(&["power", "uart"]);
        until_gpio_sleep(&mut run);
        run.input("EN", 0);
        run.input("GPIO5", 1);
        run.run_to(run.now() + 100 * MS);
        for _ in 0..2 {
            run.text.clear();
            let on = run.input("EN", 1);
            run.until_text("no wake-up source\r\n", 100 * MS);
            assert!(run.text.contains("rst:0x1 (POWERON)"), "{:?}", run.text);
            assert!(run.text.contains("boot 1 cause=0\r\n"), "{:?}", run.text);
            // QEMU counts whole ns, rounded up.
            let mut active = run.states.iter().filter(|s| s.1 == "active");
            assert!(
                active.any(|(t, _)| (on..on + 1_000).contains(t)),
                "{on} {:?}",
                run.states
            );
            run.run_to(run.now() + 20 * MS);
            assert_eq!(run.states.last().unwrap().1, "deep_sleep");
            run.input("EN", 0);
            run.run_to(run.now() + 10 * MS);
        }
        run.close();
    }
}
