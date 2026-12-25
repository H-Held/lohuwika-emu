// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Validation suite part B (emu#045): the `validate` firmware at run time on
//! `esp32` and `esp32s3`, through `lohuwika-emu serve` and the protocol
//! client. Firmware: `examples/components/lohuwika_validate` (commands and
//! `VAL <key> <value>` lines in its header), built by
//! `scripts/build-examples-esp32.sh` as `examples/esp32/validate`,
//! `examples/esp32s3/validate` and `examples/esp32s3/validate/octal`
//! (octal PSRAM). Doc with the measured numbers:
//! `docs/esp32-validation-runtime.md`.
//!
//! Every check names the real-chip expectation. Where the emulator differs,
//! one test asserts what the emulator does now and an ignored test
//! (`gap: ...`) holds the real expectation; it fails until the gap is fixed.
//!
//! Linux only: QEMU and the examples build only there (R10 of emu#006).

#[cfg(target_os = "linux")]
pub(crate) mod run {
    use std::collections::BTreeMap;
    use std::process::Child;
    use std::time::Duration;

    use crate::client::{Client, Got, STEP};
    use crate::common::{finish, read_listening, spawn_in};
    use lohuwika_emu_bridge::protocol::{ByeReason, Encoding, Message, Uart};

    pub const US: u64 = 1_000_000;
    pub const MS: u64 = 1_000_000_000;
    /// Longest `advance` horizon.
    const CHUNK: u64 = 20 * MS;
    /// Virtual time allowed for the boot up to `VAL ready 1` (boot log at
    /// 115200 baud included).
    pub const BOOT: u64 = 1_500 * MS;

    #[derive(Clone, Copy, Debug)]
    pub struct Chip {
        pub target: &'static str,
        pub tx: &'static str,
        pub rx: &'static str,
        /// Internal SRAM of the chip in bytes (datasheet).
        pub sram: i64,
    }

    pub const ESP32: Chip = Chip {
        target: "esp32",
        tx: "GPIO1",
        rx: "GPIO3",
        sram: 520 * 1024,
    };
    pub const ESP32S3: Chip = Chip {
        target: "esp32s3",
        tx: "GPIO43",
        rx: "GPIO44",
        sram: 512 * 1024,
    };
    pub const CHIPS: [Chip; 2] = [ESP32, ESP32S3];

    pub fn firmware(chip: Chip) -> &'static str {
        match chip.target {
            "esp32" => "downloads/examples/esp32/validate.bin",
            _ => "downloads/examples/esp32s3/validate.bin",
        }
    }

    pub const OCTAL: &str = "downloads/examples/esp32s3/validate/octal.bin";

    /// validate with the ESP-IDF log level INFO (bootloader and app).
    pub fn bootlog(chip: Chip) -> String {
        format!("downloads/examples/{}/validate/bootlog.bin", chip.target)
    }

    /// How a run ended.
    #[derive(Debug, PartialEq, Eq)]
    pub enum End {
        /// Still running (ended with `bye` by [`Run::finish`]).
        Alive,
        /// `bye` with an error from the endpoint.
        Error(String, String),
        /// Connection closed without `bye`.
        Closed,
    }

    /// End by an error of the emulator: `<code>: <message>`.
    pub fn endpoint_error(reason: &str) -> End {
        End::Error("P0014".to_string(), format!("endpoint error: {reason}"))
    }

    /// One `serve` session with UART0 TX mapped as output and RX as input.
    pub struct Run {
        pub chip: Chip,
        child: Child,
        client: Client,
        pub t_acc: u64,
        /// UART0 TX bytes with their start time (ps).
        pub bytes: Vec<(u64, u8)>,
        pub end: End,
        /// Wall-clock wait for one `stopped` (default `STEP`). Test
        /// infrastructure, not a chip limit: a hang still fails after it.
        pub step_wall: Duration,
    }

    impl Run {
        pub fn start(chip: Chip, firmware: &str, extra: &[&str]) -> Self {
            let mut args = vec![
                "serve",
                "--target",
                chip.target,
                "--firmware",
                firmware,
                "--encoding",
                "json",
            ];
            args.extend(extra);
            let mut child = spawn_in(&crate::root(), &args);
            let Ok(spec) = read_listening(&mut child) else {
                let (code, _, stderr) = finish(child);
                panic!("serve did not start (exit {code:?}): {stderr}");
            };
            let mut client = Client::connect(&spec, Encoding::Json);
            client.hello_with(&["uart"]);
            client.pinmap_modes(
                chip.target,
                &[(chip.tx, "out"), (chip.rx, "in"), ("EN", "in")],
            );
            Self {
                chip,
                child,
                client,
                t_acc: 0,
                bytes: Vec::new(),
                end: End::Alive,
                step_wall: STEP,
            }
        }

        /// Boots to `VAL ready 1`.
        pub fn boot(chip: Chip, firmware: &str, extra: &[&str]) -> Self {
            let mut run = Self::start(chip, firmware, extra);
            if !run.until(BOOT, |text| text.contains("VAL ready 1")) {
                let (end, text) = (format!("{:?}", run.end), run.text());
                let (code, _, stderr) = run.finish();
                panic!(
                    "{firmware}: no 'VAL ready 1' within {BOOT} ps ({end}, exit {code:?}, stderr {stderr:?}):\n{text}"
                );
            }
            run
        }

        /// One `advance` to `until` without the client's 100 ms check after
        /// `stopped` (each UART byte stops the run early). `false` once the
        /// session ended.
        fn step(&mut self, until: u64) -> bool {
            self.client.send(&Message::Advance { until });
            loop {
                match self.client.recv(self.step_wall) {
                    Got::Message(Message::Stopped { at, .. }) => {
                        self.t_acc = at;
                        return true;
                    }
                    Got::Message(Message::Uart(uart)) => {
                        assert_eq!(uart.pin, self.chip.tx, "UART on another pin");
                        self.bytes
                            .extend(uart.data.iter().map(|byte| (uart.t, *byte)));
                    }
                    Got::Message(Message::Bye(ByeReason::Error { code, text })) => {
                        self.end = End::Error(code, text);
                        return false;
                    }
                    Got::Message(_) => {}
                    Got::Closed => {
                        self.end = End::Closed;
                        return false;
                    }
                    other => panic!("{other:?} during advance (wall limit {:?})", self.step_wall),
                }
            }
        }

        /// Runs until `done(text)`, virtual time `limit` or the end of the
        /// session; returns `done(text)`.
        pub fn until(&mut self, limit: u64, done: impl Fn(&str) -> bool) -> bool {
            let mut seen = 0;
            while self.end == End::Alive && self.t_acc < limit {
                // Check only when a line ended (cheap for long output).
                if self.bytes.len() != seen && self.bytes.last().is_some_and(|b| b.1 == b'\n') {
                    seen = self.bytes.len();
                    if done(&self.text()) {
                        return true;
                    }
                }
                self.step((self.t_acc + CHUNK).min(limit));
            }
            done(&self.text())
        }

        /// Runs `duration` ps more.
        pub fn run_for(&mut self, duration: u64) {
            let end = self.t_acc + duration;
            self.until(end, |_| false);
        }

        /// Input level from `t_acc` on.
        pub fn input(&mut self, pin: &str, level: u8) {
            self.client.send(&Message::Edge {
                t: self.t_acc,
                pin: pin.to_string(),
                level,
            });
        }

        /// `line` + '\n' on UART0 RX from 100 us after `t_acc`, back to
        /// back at 115200 baud. An early stop (TX byte) discards the input
        /// bytes after it (protocol); those are sent again until all are in.
        pub fn send(&mut self, line: &str) {
            let mut data = line.as_bytes().to_vec();
            data.push(b'\n');
            // Frame time as the endpoint computes it (10 bits, 8N1).
            let frame = 10 * 1_000_000_000_000 / 115_200;
            let start = self.t_acc + 100 * US;
            let mut next = 0;
            while next < data.len() && self.end == End::Alive {
                self.client.send(&Message::Uart(Uart {
                    t: start + next as u64 * frame,
                    pin: self.chip.rx.to_string(),
                    baud: 115_200,
                    format: "8N1".to_string(),
                    data: data[next..].to_vec(),
                }));
                self.step(start + data.len() as u64 * frame);
                while next < data.len() && start + next as u64 * frame <= self.t_acc {
                    next += 1;
                }
            }
        }

        /// Sends `command` and runs until `VAL <name>_done 1` (`name`: first
        /// word) or `limit` ps more.
        pub fn command(&mut self, command: &str, limit: u64) -> bool {
            let name = command.split(' ').next().unwrap();
            let done = format!("VAL {name}_done 1");
            self.send(command);
            let end = self.t_acc + limit;
            self.until(end, |text| text.contains(&done))
        }

        pub fn text(&self) -> String {
            let bytes: Vec<u8> = self.bytes.iter().map(|(_, b)| *b).collect();
            String::from_utf8_lossy(&bytes).into_owned()
        }

        /// Bytes after `VAL ready 1` (without the ROM banner).
        pub fn after_ready(&self) -> Vec<(u64, u8)> {
            let ready = b"VAL ready 1";
            let text: Vec<u8> = self.bytes.iter().map(|(_, b)| *b).collect();
            let at = text
                .windows(ready.len())
                .position(|w| w == ready)
                .map_or(0, |n| n + ready.len());
            self.bytes[at..].to_vec()
        }

        pub fn after_ready_text(&self) -> String {
            let bytes: Vec<u8> = self.after_ready().iter().map(|(_, b)| *b).collect();
            String::from_utf8_lossy(&bytes).into_owned()
        }

        /// Last value of each `VAL <key> <int>` line.
        pub fn vals(&self) -> BTreeMap<String, i64> {
            vals(&self.text())
        }

        pub fn val(&self, key: &str) -> i64 {
            *self
                .vals()
                .get(key)
                .unwrap_or_else(|| panic!("no 'VAL {key}':\n{}", self.text()))
        }

        /// Start time (ps) of the line holding the first `needle`.
        pub fn line_time(&self, needle: &str) -> Option<u64> {
            let text: Vec<u8> = self.bytes.iter().map(|(_, b)| *b).collect();
            let at = text
                .windows(needle.len())
                .position(|w| w == needle.as_bytes())?;
            let start = text[..at]
                .iter()
                .rposition(|b| *b == b'\n')
                .map_or(0, |n| n + 1);
            Some(self.bytes[start].0)
        }

        /// Ends the session (`bye` if still alive); exit code, stdout (the
        /// memory report), stderr.
        pub fn finish(self) -> (Option<i32>, String, String) {
            let mut client = self.client;
            if self.end == End::Alive {
                client.bye();
            }
            finish(self.child)
        }
    }

    pub fn vals(text: &str) -> BTreeMap<String, i64> {
        text.lines()
            .filter_map(|line| {
                let mut parts = line.trim_end_matches('\r').strip_prefix("VAL ")?.split(' ');
                let key = parts.next()?;
                let value = parts.next()?.parse().ok()?;
                Some((key.to_string(), value))
            })
            .collect()
    }

    /// Bit time (ps) of 115200 baud from APB 80 MHz as ESP-IDF sets it
    /// (divider 694 + 7/16), see `esp32.rs`.
    pub const BIT: u64 = 8_680_469;
}

#[cfg(target_os = "linux")]
mod speed_medium {
    use std::collections::BTreeMap;
    use std::process::Command;

    use super::run::*;

    const KIB: i64 = 1024;
    const MIB: i64 = 1024 * 1024;

    // ------------------------------------------------------ 6. start-up

    /// ROM banner start per chip.
    fn rom_banner(chip: Chip) -> &'static str {
        match chip.target {
            "esp32" => "ets Jul 29 2019 12:21:46",
            _ => "ESP-ROM:esp32s3",
        }
    }

    /// Fails unless `needles` appear in `text` in this order.
    fn assert_order(target: &str, text: &str, needles: &[&str]) {
        let mut last = 0;
        for needle in needles {
            let at = text[last..]
                .find(needle)
                .unwrap_or_else(|| panic!("{target}: '{needle}' missing or out of order:\n{text}"));
            last += at + needle.len();
        }
    }

    #[test]
    fn boot_order_reset_reason_and_time_to_app_main() {
        // Real chip, ESP-IDF logs off (validate): ROM banner with the reset
        // cause, ROM loads the bootloader ("entry"), then app_main. Reset
        // reason after power-on: ROM "rst:0x1", esp_reset_reason()
        // ESP_RST_POWERON (1). Assumption: a QEMU start is a power-on.
        for chip in CHIPS {
            let run = Run::boot(chip, firmware(chip), &[]);
            let text = run.text();
            let rom = rom_banner(chip);
            assert_order(
                chip.target,
                &text,
                &[
                    rom,
                    "rst:0x1 (POWERON",
                    "entry 0x",
                    "VAL chip ",
                    "VAL ready 1",
                ],
            );
            let chip_line = format!("VAL chip {}", chip.target);
            assert!(
                text.lines().any(|line| line.trim_end() == chip_line),
                "{text}"
            );
            let vals = run.vals();
            assert_eq!(vals["reset_reason"], 1, "{}: ESP_RST_POWERON", chip.target);
            // Negative: no panic, no second boot (reset loop), no ESP-IDF log.
            assert!(!text.contains("Guru Meditation"), "{text}");
            assert_eq!(text.matches(rom).count(), 1, "{}: one boot", chip.target);
            assert!(!text.contains("boot: ESP-IDF"), "{text}");
            let rom_at = run.line_time(rom).unwrap();
            let app_main = run.line_time("VAL chip ").unwrap();
            println!(
                "{}: ROM banner at {} us, first app_main line at {} us, app_main_us {}, app_main_ccount {}, ROM text {} bytes:\n{}",
                chip.target,
                rom_at / US,
                app_main / US,
                vals["app_main_us"],
                vals["app_main_ccount"],
                text.find("VAL chip").unwrap(),
                &text[..text.find("VAL chip").unwrap()]
            );
            assert!(
                rom_at < 20 * MS,
                "{}: ROM banner at {rom_at} ps",
                chip.target
            );
            // About 51 ms (esp32.rs) plus the PSRAM probe; under 100 ms.
            assert!(
                app_main < 100 * MS,
                "{}: app_main at {app_main} ps",
                chip.target
            );
            let (code, _, stderr) = run.finish();
            assert_eq!(code, Some(0), "{stderr}");
        }
    }

    #[test]
    fn boot_log_at_info_keeps_the_session() {
        // ESP-IDF default log level INFO (validate/bootlog): bootloader and
        // app start print about 2 KB. TC-052-2: was
        // `boot_log_at_info_ends_the_session_with_emu015`; with the TX FIFO
        // (emu#052 R1) the log waits for the line, no EMU015.
        for chip in CHIPS {
            let mut run = Run::start(chip, &bootlog(chip), &[]);
            let ready = run.until(BOOT, |text| text.contains("VAL ready 1"));
            let text = run.text();
            let end = std::mem::replace(&mut run.end, End::Alive);
            let (code, _, stderr) = run.finish();
            assert!(ready, "{}: {end:?} at text {text:?}", chip.target);
            assert_eq!(end, End::Alive, "{}", chip.target);
            assert_eq!(code, Some(0), "{stderr}");
            assert!(!stderr.contains("EMU015"), "{stderr}");
        }
    }

    #[test]
    // TC-052-1: no longer ignored.
    fn gap_boot_log_at_info_arrives_and_delays_app_main() {
        // Real chip: ROM banner, 2nd stage bootloader log, app start log,
        // app_main. The log leaves at 115200 baud through a 128-byte FIFO;
        // esp_rom_printf waits for room, so app_main starts at least
        // (log bytes - 128) x 10 bits after power-on.
        for chip in CHIPS {
            let run = Run::boot(chip, &bootlog(chip), &[]);
            let text = run.text();
            assert_order(
                chip.target,
                &text,
                &[
                    rom_banner(chip),
                    "boot: ESP-IDF",
                    "boot: Loaded app from partition",
                    "cpu_start",
                    "main_task: Calling app_main()",
                    "VAL chip ",
                ],
            );
            let log_bytes = text.find("VAL chip").unwrap() as u64;
            let line_time = log_bytes.saturating_sub(128) * 10 * BIT;
            let app_main = run.line_time("VAL chip ").unwrap();
            run.finish();
            assert!(
                app_main >= line_time,
                "{}: app_main at {app_main} ps, log needs {line_time} ps",
                chip.target
            );
        }
    }

    // --------------------------------------------------- 1. heap, PSRAM

    /// Boots `firmware` on `module` with `--mem-report`, runs `heap`;
    /// returns the values, the report (stdout) and the JSON report.
    fn heap_run(
        chip: Chip,
        firmware: &str,
        module: &str,
    ) -> (BTreeMap<String, i64>, String, String) {
        let dir = crate::temp_dir(&format!("validate-heap-{module}"));
        let json = dir.join("report.json");
        let mut run = Run::boot(
            chip,
            firmware,
            &["--module", module, "--mem-report", json.to_str().unwrap()],
        );
        assert!(
            run.command("heap", 500 * MS),
            "{module}: {:?}\n{}",
            run.end,
            run.text()
        );
        // The lohuwika_mem idle hook reports the low-water mark (10 ms).
        let end = run.t_acc + 30 * MS;
        run.until(end, |_| false);
        let vals = run.vals();
        let (code, report, stderr) = run.finish();
        assert_eq!(code, Some(0), "{module}: {stderr}");
        let json = std::fs::read_to_string(&json).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        println!("{module}: {vals:?}\n{report}");
        (vals, report, json)
    }

    /// Internal heap. Real chip: the heap gets only what the image, ROM
    /// data, FreeRTOS, cache and IRAM code leave of the SRAM; free heap
    /// after boot is far below the SRAM. Bounds (assumption, ESP-IDF docs:
    /// 250 to 420 KiB heap without Wi-Fi started): more than 200 KiB, at
    /// least 64 KiB below the SRAM.
    fn check_internal(chip: Chip, vals: &BTreeMap<String, i64>) {
        let total = vals["heap_internal_total"];
        let free = vals["heap_internal_free"];
        let largest = vals["heap_internal_largest"];
        assert!(
            total < chip.sram - 64 * KIB,
            "{}: total {total}",
            chip.target
        );
        assert!(total > 200 * KIB, "{}: total {total}", chip.target);
        assert!(
            free < total && free > total / 2,
            "{}: free {free} of {total}",
            chip.target
        );
        assert!(
            largest <= free,
            "{}: largest {largest} > free {free}",
            chip.target
        );
        // Exhaustion: malloc gives NULL, no crash; nearly all free memory
        // came out in 1 KiB blocks (block headers, region ends: the rest).
        let got = vals["exhaust_internal_bytes"];
        assert!(
            got <= free && got > free * 8 / 10,
            "{}: got {got} of {free}",
            chip.target
        );
        let after = vals["heap_internal_free_after"];
        assert!(
            after.abs_diff(free) <= 2 * KIB as u64,
            "{}: free after {after}, before {free}",
            chip.target
        );
        assert_eq!(vals["malloc_huge_null"], 1);
        assert_eq!(vals["heap_done"], 1);
    }

    #[test]
    fn heap_flash_and_psram_follow_the_module() {
        // One module per PSRAM mode and per flash size on each chip.
        // Real chip: esp_flash_get_size = size in the image header (4 MiB,
        // examples/*/sdkconfig.defaults); esp_flash_get_physical_size =
        // flash chip (JEDEC ID) = module; SPIRAM heap = module PSRAM minus
        // heap overhead; ESP32 with 8 MiB maps 4 MiB (himem not used).
        let cases: [(Chip, &str, &str, i64, i64); 6] = [
            (ESP32S3, firmware(ESP32S3), "esp32-s3-wroom-1-n4", 4, 0),
            (ESP32S3, firmware(ESP32S3), "esp32-s3-wroom-1-n8r2", 8, 2),
            (ESP32S3, OCTAL, "esp32-s3-wroom-1-n16r8", 16, 8),
            (ESP32, firmware(ESP32), "esp32-wroom-32e-n16", 16, 0),
            (ESP32, firmware(ESP32), "esp32-wroom-32e-n8r2", 8, 2),
            (ESP32, firmware(ESP32), "esp32-wrover-e-n4r8", 4, 4),
        ];
        for (chip, firmware, module, flash_mib, psram_mib) in cases {
            let (vals, report, json) = heap_run(chip, firmware, module);
            check_internal(chip, &vals);
            assert_eq!(vals["flash_size_err"], 0, "{module}");
            assert_eq!(vals["flash_size"], 4 * MIB, "{module}: image header");
            assert_eq!(vals["flash_physical"], flash_mib * MIB, "{module}");
            assert_eq!(vals["psram_size"], psram_mib * MIB, "{module}");
            let spiram = vals["heap_spiram_total"];
            if psram_mib == 0 {
                assert_eq!(spiram, 0, "{module}");
                assert!(!vals.contains_key("exhaust_spiram_bytes"), "{module}");
                assert!(
                    report.contains(&format!(
                        "heap: spiram none (firmware uses PSRAM, module '{module}' has none)\n"
                    )),
                    "{report}"
                );
                assert!(json.contains("\"spiram\":null"), "{json}");
            } else {
                let size = psram_mib * MIB;
                assert!(
                    spiram <= size && spiram > size - 64 * KIB,
                    "{module}: SPIRAM heap {spiram}"
                );
                let got = vals["exhaust_spiram_bytes"];
                assert!(
                    got <= spiram && got > spiram - 128 * KIB,
                    "{module}: got {got}"
                );
                assert!(
                    report.contains(&format!("heap: spiram {spiram} bytes,")),
                    "{report}"
                );
                assert!(
                    json.contains(&format!("\"spiram\":{{\"total\":{spiram},")),
                    "{json}"
                );
            }
            // The exhaustion pulled the internal low-water mark of the
            // report (MALLOC_CAP_INTERNAL, same lines on a board's console)
            // down to what the 1 KiB blocks left. ESP32: its 32-bit-only
            // IRAM heap (not 8-bit capable, not taken; about 36 KiB) stays
            // free.
            let line = report
                .lines()
                .find(|l| l.starts_with("heap: internal"))
                .unwrap();
            let min_free: i64 = line
                .split(", min free ")
                .nth(1)
                .unwrap()
                .split(' ')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let free = vals["heap_internal_free"];
            let rest = free - vals["exhaust_internal_bytes"];
            assert!(
                min_free <= rest + 64 * KIB && min_free < free / 4,
                "{module}: {line}"
            );
            assert!(json.contains("\"hooks\":true"), "{json}");
        }
    }

    #[test]
    fn psram_of_the_other_mode_is_not_found() {
        // Negative. Real chip: firmware for quad PSRAM on an octal module
        // (and the reverse) finds no PSRAM and boots on
        // (CONFIG_SPIRAM_IGNORE_NOTFOUND).
        for (firmware, module) in [
            (firmware(ESP32S3), "esp32-s3-wroom-1-n8r8"),
            (OCTAL, "esp32-s3-wroom-1-n4r2"),
        ] {
            let (vals, report, _) = heap_run(ESP32S3, firmware, module);
            assert_eq!(vals["psram_size"], 0, "{module}");
            assert_eq!(vals["heap_spiram_total"], 0, "{module}");
            assert!(
                report.contains("heap: spiram none (firmware uses PSRAM, none found)\n"),
                "{report}"
            );
            check_internal(ESP32S3, &vals);
        }
    }

    // ------------------------------------------------- 2. memory fill

    #[test]
    fn memory_fill_of_validate() {
        // `mem` on the validate ELFs (numbers in the doc). Real build: the
        // app fits its 1500 KiB partition, every region below its size.
        for (elf, module) in [
            (
                "downloads/examples/esp32/build-validate/validate.elf",
                "esp32-wroom-32e-n4",
            ),
            (
                "downloads/examples/esp32s3/build-validate/validate.elf",
                "esp32-s3-wroom-1-n8r2",
            ),
        ] {
            let output = Command::new(env!("CARGO_BIN_EXE_lohuwika-emu"))
                .current_dir(crate::root())
                .args(["mem", elf, "--module", module])
                .output()
                .unwrap();
            let stdout = String::from_utf8(output.stdout).unwrap();
            let stderr = String::from_utf8(output.stderr).unwrap();
            println!("{elf}:\n{stdout}");
            assert_eq!((output.status.code(), stderr.as_str()), (Some(0), ""));
            let app = stdout
                .lines()
                .find(|line| line.starts_with("app 'factory'"))
                .unwrap_or_else(|| panic!("{stdout}"));
            let fields: Vec<&str> = app.split_whitespace().skip(2).collect();
            assert_eq!(fields[2], (1500 * 1024).to_string(), "{app}");
        }
        // Negative: ESP32-S3 ELF with an ESP32 module.
        let (code, stderr) = mem_other_chip(
            "downloads/examples/esp32s3/build-validate/validate.elf",
            "esp32-wroom-32e-n4",
        );
        assert_eq!(code, Some(1));
        assert_eq!(
            stderr,
            "error EMU011: firmware 'downloads/examples/esp32s3/build-validate/validate.elf' is not for esp32\n"
        );
    }

    /// Exit code and stderr of `mem <elf> --module <module>`.
    fn mem_other_chip(elf: &str, module: &str) -> (Option<i32>, String) {
        let output = Command::new(env!("CARGO_BIN_EXE_lohuwika-emu"))
            .current_dir(crate::root())
            .args(["mem", elf, "--module", module])
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8(output.stderr).unwrap(),
        )
    }

    #[test]
    fn gap_mem_refuses_an_esp32_elf_for_an_esp32s3_module() {
        // Negative, as the reverse (docs/memory.md, EMU011). Was gap G7,
        // fixed by emu#055 (exit 0 and an S3 table before).
        let (code, stderr) = mem_other_chip(
            "downloads/examples/esp32/build-validate/validate.elf",
            "esp32-s3-wroom-1-n8r2",
        );
        assert_eq!(code, Some(1));
        assert_eq!(
            stderr,
            "error EMU011: firmware 'downloads/examples/esp32/build-validate/validate.elf' is not for esp32s3\n"
        );
    }

    // ------------------------------------------- 3. NVS ("EEPROM") wear

    #[test]
    fn gap_sector_erase_takes_real_time() {
        // Real chip: 4 KiB sector erase typ. 45 ms, max 300 to 400 ms (SPI
        // NOR flash datasheets). Lower bound 20 ms (assumption: no module
        // flash erases faster). Was gap G2, fixed by emu#051 (TC-051-1): the
        // emulator takes the typical time.
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            assert!(run.command("wear 20", 60_000 * MS), "{:?}", run.end);
            let avg = run.val("wear_erase_us_avg");
            let fails = run.val("wear_fails");
            run.finish();
            println!("{}: erase {avg} us", chip.target);
            assert!(avg >= 20_000, "{}: erase {avg} us", chip.target);
            assert!(
                (45_000..=47_000).contains(&avg),
                "{}: erase {avg} us",
                chip.target
            );
            assert_eq!(fails, 0, "{}", chip.target);
        }
    }

    #[test]
    fn en_reset_during_an_erase_boots_again() {
        // Negative (emu#051): power off ends the erase. The flash is not
        // busy at the next start: the ROM loads the firmware, erases work.
        // Limit: ROM and bootloader read through the cache model, which does
        // not know the busy time; a busy time kept over the reset is not seen.
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &["--flash-endurance", "1"]);
            run.send("wear 1000");
            run.run_for(60 * MS);
            run.input("EN", 0);
            run.run_for(MS);
            run.input("EN", 1);
            let limit = run.t_acc + BOOT;
            assert!(
                run.until(limit, |text| text.matches("VAL ready 1").count() == 2),
                "{}: {:?}\n{}",
                chip.target,
                run.end,
                run.text()
            );
            assert!(!run.text().contains("VAL wear_"), "{}", run.text());
            assert!(run.command("wear 2", 1_000 * MS), "{}", run.text());
            assert_eq!(run.val("wear_fails"), 0, "{}", chip.target);
            let (code, _, stderr) = run.finish();
            assert_eq!(code, Some(0), "{stderr}");
            // The second erase (45 ms each) had started at EN low.
            assert_eq!(stderr.lines().count(), 1, "{stderr}");
            assert!(
                stderr.starts_with("warning EMU045: erase 2 of flash sector 0x"),
                "{stderr}"
            );
        }
    }

    // ---------------------------------------------- 4. ISR and serial

    #[test]
    fn esp_rom_printf_in_an_isr_works() {
        // Real chip: esp_rom_printf writes the UART FIFO directly, allowed
        // in an ISR. Ten lines from a 1 ms esp_timer ISR, all arrive.
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            assert!(
                run.command("isr_rom 10", 500 * MS),
                "{:?}\n{}",
                run.end,
                run.text()
            );
            let text = run.text();
            let (code, _, stderr) = run.finish();
            assert_eq!(code, Some(0), "{stderr}");
            assert_eq!(text.matches("VAL isr_rom_line ").count(), 10, "{text}");
            assert_eq!(vals(&text)["isr_rom_ticks"], 10);
            assert!(!text.contains("Guru Meditation"), "{text}");
        }
    }

    #[test]
    fn printf_in_an_isr_aborts() {
        // Real chip (ESP-IDF v6.1.1, picolibc): printf takes the stdout
        // lock (recursive mutex); in an ISR that is abort(): "abort() was
        // called at PC ... on core 0", backtrace, then (validate:
        // PANIC_PRINT_HALT) "CPU halted.". Emulator: same.
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            let done = run.command("isr_printf", 500 * MS);
            let text = run.after_ready_text();
            let end = std::mem::replace(&mut run.end, End::Alive);
            let (code, _, stderr) = run.finish();
            println!("{}: {end:?} {code:?} {stderr:?}\n{text}", chip.target);
            assert!(!done, "{}", chip.target);
            assert_order(
                chip.target,
                &text,
                &[
                    "VAL isr_printf_armed 1",
                    "abort() was called at PC 0x",
                    " on core 0",
                    "Backtrace: ",
                    "CPU halted.",
                ],
            );
            // Negative: the line of the ISR never comes out.
            assert!(!text.contains("VAL isr_printf_line"), "{text}");
            assert_eq!((end, code), (End::Alive, Some(0)), "{stderr}");
        }
    }

    #[test]
    fn panic_text_arrives_before_the_reboot_ends_the_session() {
        // emu#054 (was gap G6): default panic setting of ESP-IDF (print,
        // reboot). Real chip: the handler waits until the UART is empty,
        // then resets. Emulator: the text goes out at its line time, then
        // QEMU ends at the reset (EMU010). Before, the bytes that waited
        // for the line were lost.
        let chip = CHIPS
            .into_iter()
            .find(|chip| chip.target == "esp32s3")
            .unwrap();
        let mut run = Run::start(chip, "downloads/examples/esp32s3/panic.bin", &[]);
        run.run_for(2_000 * MS);
        let text = run.text();
        let bytes = run.bytes.clone();
        let end = std::mem::replace(&mut run.end, End::Alive);
        let (code, _, stderr) = run.finish();
        println!("{end:?} {code:?} {stderr:?}\n{text}");
        assert_order(
            chip.target,
            &text,
            &[
                "abort() was called at PC 0x",
                " on core 0",
                "Backtrace: ",
                "Rebooting...",
            ],
        );
        assert!(text.ends_with("Rebooting...\r\n"), "{text:?}");
        // One frame (10 bits at 115200 baud) apart at least.
        for pair in bytes.windows(2) {
            assert!(pair[1].0 - pair[0].0 >= 86 * US, "{pair:?}");
        }
        // Negative: the reset still ends the session, no second boot.
        assert_eq!(text.matches(rom_banner(chip)).count(), 1, "{text}");
        let reason = "EMU010: 'downloads/esp32/qemu/bin/qemu-system-xtensa' exited with code 0 \
                      during the run";
        assert_eq!(end, endpoint_error(reason));
        assert_eq!(code, Some(1));
        assert!(stderr.ends_with(&format!("error {reason}\n")), "{stderr}");
    }

    #[test]
    fn printf_flood_inside_the_bridge_queue_is_line_timed() {
        // 500 bytes at once. As on the chip: all bytes arrive, one frame (10
        // bits) apart; printf blocks until all but 128 (FIFO) are out.
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            assert!(
                run.command("flood 500", 500 * MS),
                "{:?}\n{}",
                run.end,
                run.text()
            );
            let flood: Vec<u64> = run
                .after_ready()
                .into_iter()
                .filter(|(_, b)| *b == b'F')
                .map(|(t, _)| t)
                .collect();
            let vals = run.vals();
            let (code, _, stderr) = run.finish();
            assert_eq!(code, Some(0), "{stderr}");
            assert_eq!(flood.len(), 500 - 10, "{}: 10 line ends", chip.target);
            let span = flood.last().unwrap() - flood[0];
            println!(
                "{}: flood_us {} (firmware), line span {} us",
                chip.target,
                vals["flood_us"],
                span / US
            );
            assert!(
                span >= 489 * 10 * BIT * 99 / 100,
                "{}: span {span} ps",
                chip.target
            );
            assert!(
                // TC-052-2: was below 5 ms. 372 x 86.8 us = 32.3 ms (emu#052
                // R1); all 500 bytes take 43.4 ms.
                (32_000..43_400).contains(&vals["flood_us"]),
                "{}: printf took {} us",
                chip.target,
                vals["flood_us"]
            );
        }
    }

    #[test]
    // TC-052-1: no longer ignored.
    fn gap_printf_flood_blocks_like_a_real_uart() {
        // Real chip: 500 bytes, 128 fit the FIFO, the rest leave at 86.8 us
        // each: printf returns after at least (500 - 128) x 86.8 us = 32 ms.
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            assert!(run.command("flood 500", 500 * MS), "{:?}", run.end);
            let us = run.val("flood_us");
            run.finish();
            assert!(us >= 32_000, "{}: printf took {us} us", chip.target);
        }
    }

    #[test]
    fn printf_flood_past_the_bridge_queue_keeps_the_session() {
        // 3000 bytes, more than the 1024 of the bridge queue. TC-052-2: was
        // `printf_flood_past_the_bridge_queue_ends_the_session`; printf now
        // waits for the TX FIFO (emu#052 R1). EMU015 for firmware that
        // ignores a full FIFO: bridge/tests/abi.rs.
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            let done = run.command("flood 3000", 500 * MS);
            let end = std::mem::replace(&mut run.end, End::Alive);
            let (code, _, stderr) = run.finish();
            assert!(done, "{}: {end:?}", chip.target);
            assert_eq!(end, End::Alive, "{}", chip.target);
            assert_eq!(code, Some(0), "{stderr}");
            assert!(!stderr.contains("EMU015"), "{stderr}");
        }
    }

    #[test]
    // TC-052-1: no longer ignored.
    fn gap_printf_flood_of_3000_bytes_arrives() {
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            assert!(run.command("flood 3000", 2_000 * MS), "{:?}", run.end);
            let count = run.after_ready().iter().filter(|(_, b)| *b == b'F').count();
            run.finish();
            assert_eq!(count, 3000 - 60, "{}", chip.target);
        }
    }

    /// `mixed 60`: '!' from a 1 ms ISR while main prints 600 bytes. Marks
    /// between the first and the last 'M', all marks, main printf time.
    fn mixed(chip: Chip) -> (usize, usize, i64) {
        let mut run = Run::boot(chip, firmware(chip), &[]);
        assert!(
            run.command("mixed 60", 1_000 * MS),
            "{:?}\n{}",
            run.end,
            run.text()
        );
        let text = run.after_ready_text();
        let main_us = run.val("mixed_main_us");
        let (code, _, stderr) = run.finish();
        assert_eq!(code, Some(0), "{stderr}");
        let block = &text[text.find('M').unwrap()..=text.rfind('M').unwrap()];
        assert_eq!(block.matches('M').count(), 600 - 12, "{}", chip.target);
        (
            block.matches('!').count(),
            text.matches('!').count(),
            main_us,
        )
    }

    #[test]
    fn isr_output_during_a_printf_flood_is_not_lost() {
        // As on the chip: every '!' of the ISR and every byte of main
        // arrive; the marks mix into main's text while its printf waits.
        for chip in CHIPS {
            let (inside, all, main_us) = mixed(chip);
            println!(
                "{}: '!' inside main block {inside}, all {all}, main printf {main_us} us",
                chip.target
            );
            assert_eq!(all, 60, "{}: marks", chip.target);
            // TC-052-2: was at most 2 marks (emu#052 R1).
            assert!(inside >= 30, "{}: {inside} marks inside", chip.target);
        }
    }

    #[test]
    // TC-052-1: no longer ignored.
    fn gap_isr_output_interleaves_with_a_blocked_printf() {
        // Real chip: main's printf blocks about 41 ms ((600 - 128) x
        // 86.8 us); the 1 ms ISR puts its '!' into the FIFO meanwhile:
        // about 40 marks inside main's block.
        for chip in CHIPS {
            let (inside, _, main_us) = mixed(chip);
            assert!(main_us >= 40_000, "{}: main {main_us} us", chip.target);
            assert!(inside >= 30, "{}: {inside} marks inside", chip.target);
        }
    }

    // ------------------------------------------------ 5. compute limits

    fn compute(chip: Chip) -> BTreeMap<String, i64> {
        let mut run = Run::boot(chip, firmware(chip), &[]);
        assert!(
            run.command("compute", 2_000 * MS),
            "{:?}\n{}",
            run.end,
            run.text()
        );
        let vals = run.vals();
        let (code, _, stderr) = run.finish();
        assert_eq!(code, Some(0), "{stderr}");
        println!("{}: {vals:?}", chip.target);
        vals
    }

    #[test]
    fn integer_wrap_float_double_and_instruction_time() {
        // Real chip: int32 wraps (two's complement), float 2^24 + 1 rounds
        // to 2^24, 1.0f / 0 = inf (no trap), double is software (no double
        // FPU) and costs several times the single-precision FPU. CPU
        // 240 MHz (validate sdkconfig).
        for chip in CHIPS {
            let vals = compute(chip);
            assert_eq!(vals["i32_wrap"], i64::from(i32::MIN));
            assert_eq!(vals["u32_wrap"], 0);
            assert_eq!(vals["f32_16777217"], 16_777_216);
            assert_eq!(vals["fdiv0_inf"], 1);
            assert_eq!(vals["cpu_ticks_per_us"], 240);
            let ratio = vals["double_cycles"] as f64 / vals["float_cycles"] as f64;
            assert!(ratio > 3.0, "{}: double/float {ratio}", chip.target);
            // Emulator: -icount shift=2, 4 ns per instruction whatever the
            // instruction; 100000 passes of addi + bnez = 800 us.
            assert!(
                (790..=820).contains(&vals["loop_us"]),
                "{}: loop {} us",
                chip.target,
                vals["loop_us"]
            );
        }
    }

    #[test]
    #[ignore = "gap emu#056: QEMU -icount shift=2 runs 1 instruction per 4 ns; not cycle accurate (taken branch, FPU, memory wait states)"]
    fn gap_instruction_timing_is_cycle_accurate() {
        // Real chip at 240 MHz: at least 1 cycle per instruction, a taken
        // branch more; 200000 instructions take >= 200000 cycles = 833 us.
        for chip in CHIPS {
            let vals = compute(chip);
            let (us, cycles) = (vals["loop_us"], vals["loop_cycles"]);
            assert!(
                cycles >= 200_000 && us >= 833,
                "{}: {cycles} cycles, {us} us",
                chip.target
            );
        }
    }

    /// CCOUNT cycles per us over 10 ms of esp_timer.
    fn ccount_mhz(vals: &BTreeMap<String, i64>) -> f64 {
        vals["ccount_10ms"] as f64 / vals["ccount_10ms_us"] as f64
    }

    #[test]
    fn cycle_counter_rate() {
        // Real chip: CCOUNT counts CPU cycles: 240 MHz x 10 ms = 2400000
        // (+-1 %). Both targets: same. TC-053-1: the ESP32-S3 counted at
        // 40 MHz before emu#053 (was gap G5).
        for (chip, mhz) in [(ESP32, 240.0), (ESP32S3, 240.0)] {
            let per_us = ccount_mhz(&compute(chip));
            assert!(
                (per_us - mhz).abs() <= mhz / 100.0,
                "{}: {per_us} MHz",
                chip.target
            );
        }
    }

    #[test]
    fn gap_esp32s3_cycle_counter_runs_at_240_mhz() {
        let per_us = ccount_mhz(&compute(ESP32S3));
        assert!((per_us - 240.0).abs() <= 2.4, "{per_us} MHz");
    }

    #[test]
    fn en_reset_sets_the_cpu_clock_back() {
        // Negative (emu#053): the 240 MHz of the firmware do not survive
        // EN low. ROM and bootloader wait in CPU cycles, so the second boot
        // takes as long as the first only at the reset clock.
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            let boot = |text: &str| {
                let vals = vals(text);
                (vals["app_main_us"], vals["app_main_ccount"])
            };
            let first = run.text();
            run.input("EN", 0);
            run.run_for(MS);
            run.input("EN", 1);
            let limit = run.t_acc + BOOT;
            assert!(
                run.until(limit, |text| text.matches("VAL ready 1").count() == 2),
                "{}: {:?}\n{}",
                chip.target,
                run.end,
                run.text()
            );
            let second = run.text()[first.len()..].to_string();
            run.finish();
            println!("{}: {:?} {:?}", chip.target, boot(&first), boot(&second));
            let (us, again) = (boot(&first).0, boot(&second).0);
            assert!(us.abs_diff(again) <= 100, "{}: {us} {again}", chip.target);
        }
    }

    #[test]
    fn integer_division_by_zero_panics() {
        // Real chip: QUOS raises IntegerDivideByZero: "Guru Meditation
        // Error: Core  0 panic'ed (IntegerDivideByZero)". validate halts
        // after the panic (CONFIG_ESP_SYSTEM_PANIC_PRINT_HALT): the session
        // stays up, no reset.
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            let done = run.command("div0", 500 * MS);
            let text = run.after_ready_text();
            let end = std::mem::replace(&mut run.end, End::Alive);
            let (code, _, stderr) = run.finish();
            println!("{}: {end:?} {code:?} {stderr:?}\n{text}", chip.target);
            assert!(!done, "{}", chip.target);
            assert!(text.contains("VAL div0_start 1"), "{text}");
            assert!(!text.contains("VAL div0_result"), "{text}");
            assert!(
                text.contains("Guru Meditation Error: Core  0 panic'ed (IntegerDivideByZero)"),
                "{text}"
            );
            assert_eq!(end, End::Alive, "{}", chip.target);
            assert_eq!(code, Some(0), "{stderr}");
        }
    }

    // --------------------------------------------------------- 7. Wi-Fi

    #[test]
    fn wifi_start_on_dev() {
        // Real chip: esp_wifi_init, esp_wifi_set_mode(STA), esp_wifi_start
        // return ESP_OK (0) within milliseconds. Emulator on `dev` (Wi-Fi
        // model: emu#025, another branch): init and set_mode return 0;
        // esp_wifi_start: ESP32 panics in the PHY start, ESP32-S3 never
        // returns (1 s virtual).
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            let done = run.command("wifi", 1_000 * MS);
            let text = run.after_ready_text();
            let end = std::mem::replace(&mut run.end, End::Alive);
            let (code, _, stderr) = run.finish();
            println!("{}: {end:?} {code:?} {stderr:?}\n{text}", chip.target);
            assert!(!done, "{}", chip.target);
            let vals = vals(&text);
            assert_eq!(vals["wifi_init"], 0, "{text}");
            assert_eq!(vals["wifi_mode"], 0, "{text}");
            assert!(!vals.contains_key("wifi_start"), "{text}");
            assert_eq!(
                text.contains(
                    "assert failed: esp_phy_enable phy_init.c:294 (phy_module_has_clock_bits(PHY_INIT_MODEM_CLOCK_REQUIRED_BITS))"
                ),
                chip.target == "esp32",
                "{text}"
            );
            assert_eq!((end, code), (End::Alive, Some(0)), "{stderr}");
        }
    }

    #[test]
    #[ignore = "gap emu#025: no Wi-Fi model on dev: esp_wifi_start panics (ESP32) or never returns (ESP32-S3)"]
    fn gap_wifi_start_returns_ok() {
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            assert!(
                run.command("wifi", 1_000 * MS),
                "{:?}\n{}",
                run.end,
                run.text()
            );
            let start = run.val("wifi_start");
            run.finish();
            assert_eq!(start, 0, "{}", chip.target);
        }
    }

    /// stderr lines of a run with `wear <n>` and `extra` serve options.
    fn wear_run(chip: Chip, n: u32, extra: &[&str]) -> (bool, End, Option<i32>, String) {
        let mut run = Run::boot(chip, firmware(chip), extra);
        let done = run.command(&format!("wear {n}"), 60_000 * MS);
        let end = std::mem::replace(&mut run.end, End::Alive);
        let (code, _, stderr) = run.finish();
        (done, end, code, stderr)
    }

    /// `<head>erase 21 of flash sector 0x<6 hex> exceeds the endurance of
    /// 20 cycles`: the sector of the phy_init partition the firmware wears.
    fn is_wear_line(line: &str, head: &str) -> bool {
        let Some(rest) = line.strip_prefix(head) else {
            return false;
        };
        let Some(rest) = rest.strip_prefix("erase 21 of flash sector 0x") else {
            return false;
        };
        let (hex, tail) = rest.split_at(6.min(rest.len()));
        hex.len() == 6
            && hex.bytes().all(|b| b.is_ascii_hexdigit())
            && tail == " exceeds the endurance of 20 cycles"
    }

    #[test]
    fn flash_endurance_warns_once_per_sector() {
        // emu#050: limit 20 erases per 4 KiB sector, action warn (default):
        // 25 erase cycles of one sector give one EMU045 warning at the 21st
        // erase; the firmware goes on, every cycle succeeds (no data loss
        // modelled, the report is the result).
        for chip in CHIPS {
            let (done, end, code, stderr) = wear_run(chip, 25, &["--flash-endurance", "20"]);
            assert!(done, "{}: {end:?}", chip.target);
            assert_eq!(code, Some(0), "{}: {stderr}", chip.target);
            let lines: Vec<&str> = stderr.lines().collect();
            assert_eq!(lines.len(), 1, "{}: {stderr}", chip.target);
            assert!(is_wear_line(lines[0], "warning EMU045: "), "{stderr}");
        }
    }

    #[test]
    fn flash_endurance_with_error_ends_the_session_with_emu046() {
        // Negative: same run, action error: the 21st erase ends the session.
        for chip in CHIPS {
            let (done, end, code, stderr) = wear_run(
                chip,
                25,
                &[
                    "--flash-endurance",
                    "20",
                    "--flash-endurance-action",
                    "error",
                ],
            );
            assert!(!done, "{}", chip.target);
            // TC-010-1: the reason comes as `bye` `P0014` (emu#010), the same
            // text as on stderr.
            let reason = stderr.trim_end().strip_prefix("error ").unwrap_or_default();
            assert_eq!(end, endpoint_error(reason), "{}", chip.target);
            assert_eq!(code, Some(1), "{}: {stderr}", chip.target);
            let lines: Vec<&str> = stderr.lines().collect();
            assert_eq!(lines.len(), 1, "{}: {stderr}", chip.target);
            assert!(is_wear_line(lines[0], "error EMU046: "), "{stderr}");
        }
    }

    #[test]
    fn flash_below_its_endurance_reports_nothing() {
        // 25 erases under a limit of 100 (also boot and NVS erases): quiet.
        for chip in CHIPS {
            let (done, end, code, stderr) = wear_run(
                chip,
                25,
                &[
                    "--flash-endurance",
                    "100",
                    "--flash-endurance-action",
                    "error",
                ],
            );
            assert!(done, "{}: {end:?}", chip.target);
            assert_eq!((code, stderr.as_str()), (Some(0), ""), "{}", chip.target);
        }
    }

    /// emu#092 R2: a step longer than `step_wall` still fails with
    /// `Timeout during advance` and names the limit. NVS writes take
    /// hundreds of ms of wall time per step, far over 1 ms.
    #[test]
    #[should_panic(expected = "Timeout during advance (wall limit 1ms)")]
    fn step_over_the_wall_limit_fails_with_timeout() {
        let chip = CHIPS[0];
        let mut run = Run::boot(chip, firmware(chip), &[]);
        run.step_wall = std::time::Duration::from_millis(1);
        run.command("nvs 2000", 60_000 * MS);
    }
}

#[cfg(target_os = "linux")]
mod speed_slow {
    use super::run::*;
    use std::time::Duration;

    /// Wall-clock limit per 20 ms step for the NVS test (emu#092,
    /// TC-092-1). Measured at load 7 on 8 cores: up to 6.7 s per step
    /// (flash writes under QEMU); the default 10 s failed at load 11.
    /// 60 s still ends a hung step.
    const NVS_STEP_WALL: Duration = Duration::from_secs(60);

    #[test]
    fn nvs_rewrites_and_sector_erases_keep_working() {
        // Real chip: NVS spreads writes over its pages (wear levelling); a
        // sector lasts at least 100k erase cycles, so 2000 writes of one
        // key and 300 erases of one sector all succeed. Same on the
        // emulator, which has no wear model (gap_sector_* tests). Slow:
        // about 190 s on the host (NVS flash writes under QEMU).
        for chip in CHIPS {
            let mut run = Run::boot(chip, firmware(chip), &[]);
            run.step_wall = NVS_STEP_WALL;
            assert!(
                run.command("nvs 2000", 60_000 * MS),
                "{:?}\n{}",
                run.end,
                run.text()
            );
            assert!(
                run.command("wear 300", 60_000 * MS),
                "{:?}\n{}",
                run.end,
                run.text()
            );
            let vals = run.vals();
            let t = run.t_acc;
            let (code, _, stderr) = run.finish();
            assert_eq!(code, Some(0), "{stderr}");
            println!("{}: {vals:?}, virtual end {} ms", chip.target, t / MS);
            assert_eq!(vals["nvs_init"], 0);
            assert_eq!(vals["nvs_open"], 0);
            assert_eq!(vals["nvs_fails"], 0);
            assert_eq!(vals["nvs_get"], 0);
            assert_eq!(vals["nvs_last"], 1999);
            assert_eq!(vals["wear_cycles"], 300);
            assert_eq!(vals["wear_fails"], 0);
            assert_eq!(vals["wear_first_fail"], -1);
        }
    }
}

/// `serve --flash-endurance` options (emu#050): checked before the target
/// starts, so no emulator is needed.
mod flash_endurance_options {
    use crate::common::{finish, spawn_in};

    fn serve(args: &[&str]) -> (Option<i32>, String, String) {
        let mut all = vec!["serve"];
        all.extend(args);
        finish(spawn_in(&crate::root(), &all))
    }

    #[test]
    fn bad_flash_endurance_values_are_emu006() {
        let s3 = ["--target", "esp32s3", "--firmware", "x.bin"];
        for (extra, text) in [
            (
                vec!["--flash-endurance", "0"],
                "invalid value '0' for '--flash-endurance'; expected 1 to 4294967295",
            ),
            (
                vec!["--flash-endurance", "many"],
                "invalid value 'many' for '--flash-endurance'; expected 1 to 4294967295",
            ),
            (
                vec![
                    "--flash-endurance",
                    "10",
                    "--flash-endurance-action",
                    "stop",
                ],
                "invalid value 'stop' for '--flash-endurance-action'; expected warn or error",
            ),
            (
                vec!["--flash-endurance-action", "error"],
                "'--flash-endurance-action' needs '--flash-endurance <cycles>'",
            ),
        ] {
            let mut args = s3.to_vec();
            args.extend(&extra);
            let (code, stdout, stderr) = serve(&args);
            assert_eq!((code, stdout.as_str()), (Some(2), ""), "{extra:?}");
            assert_eq!(
                stderr,
                format!("error EMU006: {text}; see 'lohuwika-emu --help'\n"),
                "{extra:?}"
            );
        }
    }

    #[test]
    fn flash_endurance_needs_an_esp32_target() {
        let (code, stdout, stderr) = serve(&[
            "--target",
            "atmega328p",
            "--firmware",
            "x.hex",
            "--flash-endurance",
            "5",
        ]);
        assert_eq!((code, stdout.as_str()), (Some(2), ""));
        assert_eq!(
            stderr,
            "error EMU006: '--flash-endurance' needs target esp32 or esp32s3, not 'atmega328p'; \
             see 'lohuwika-emu --help'\n"
        );
    }
}
