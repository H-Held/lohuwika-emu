// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Target `esp32s3` (emu#006) through `lohuwika-emu serve`: Espressif QEMU with
//! the lohuwika-emu hooks, ESP-IDF example firmware, protocol. Needs
//! `sh scripts/fetch-esp32.sh` and `sh scripts/build-examples-esp32.sh`;
//! without them the tests fail with the `EMU008` text (R10), they are not
//! skipped.
//!
//! Times: QEMU runs with `-icount shift=2` (4 ns per instruction of either
//! core). ROM, bootloader and ESP-IDF start take about 51 ms of virtual time
//! before `app_main`; the ROM prints its banner on UART0 (GPIO43) during
//! that time.

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "../../bridge/tests/client/mod.rs"]
mod client;

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

use common::{finish, spawn_in};

// Target `esp32` (emu#021).
#[path = "esp32/classic.rs"]
mod classic;
// EN and strapping pins of `esp32` (emu#048; `speed_medium` tests, CI job
// `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/classic_en.rs"]
mod classic_en;
// Wi-Fi on the simulated radio medium (emu#025).
#[path = "esp32/wifi.rs"]
mod wifi;

// emu#027: Bluetooth LE.
#[path = "esp32/ble.rs"]
mod ble;

// emu#026: ESP-NOW, further boards on the medium.
#[path = "esp32/espnow.rs"]
mod espnow;

// Modules and memory reports (emu#022).
#[path = "esp32/mem.rs"]
mod mem;

// TC-018-2: on Windows the program is `qemu-system-xtensa.exe` (emu#018 R1,
// Windows package); the fake build and the expected EMU008 path follow.
#[cfg(not(windows))]
const PROGRAM: &str = "downloads/esp32/qemu/bin/qemu-system-xtensa";
#[cfg(windows)]
const PROGRAM: &str = "downloads/esp32/qemu/bin/qemu-system-xtensa.exe";
const ROM: &str = "downloads/esp32/qemu/share/qemu/esp32s3_rev0_rom.bin";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Empty folder for one test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lohuwika-emu-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `files` as empty files below `dir`.
fn touch(dir: &Path, files: &[&str]) {
    for file in files {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"").unwrap();
    }
}

/// Exit code, stdout, stderr of `serve --target esp32s3 ...` in `dir`.
fn serve_in(dir: &Path, firmware: Option<&str>) -> (Option<i32>, String, String) {
    let mut args = vec!["serve", "--target", "esp32s3"];
    if let Some(firmware) = firmware {
        args.extend(["--firmware", firmware]);
    }
    finish(spawn_in(dir, &args))
}

// ---------------------------------------------------------------- fast

#[test]
fn missing_build_is_emu008() {
    // R10: empty folder, no QEMU build.
    let dir = temp_dir("esp-build");
    let (code, stdout, stderr) = serve_in(&dir, Some("blink.bin"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert_eq!(
        stderr,
        format!("error EMU008: target 'esp32s3' needs '{PROGRAM}'; run scripts/fetch-esp32.sh\n")
    );
}

#[test]
fn missing_rom_is_emu028() {
    // R3: QEMU there, ROM missing.
    // TC-018-1: the ROM is no longer a file of the build (EMU008) but comes
    // from ESP32S3_ROM_PATH, the build, the cache or a download (emu#018
    // R10); a missing ESP32S3_ROM_PATH file is EMU028, before any download.
    let dir = temp_dir("esp-rom");
    touch(&dir, &[PROGRAM]);
    let mut image = vec![0xFF; 4 << 20];
    image[0] = 0xE9;
    image[12] = 9;
    image[13] = 0;
    std::fs::write(dir.join("blink.bin"), image).unwrap();
    let missing = dir.join("no-rom.bin");
    let child = std::process::Command::new(env!("CARGO_BIN_EXE_lohuwika-emu"))
        .current_dir(&dir)
        .env("ESP32S3_ROM_PATH", &missing)
        .args(["serve", "--target", "esp32s3", "--firmware", "blink.bin"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let (code, stdout, stderr) = finish(child);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert!(
        stderr.starts_with(&format!(
            "error EMU028: ESP32-S3 ROM 'esp32s3_rev0_rom.bin' not available: \
             ESP32S3_ROM_PATH '{}': ",
            missing.display()
        )),
        "{stderr}"
    );
    assert!(
        stderr.trim_end().ends_with("or set ESP32S3_ROM_PATH"),
        "{stderr}"
    );
    assert_eq!(stderr.lines().count(), 1, "{stderr}");
}

#[test]
fn missing_firmware_option_is_emu006() {
    let (code, stdout, stderr) = serve_in(&root(), None);
    assert_eq!((code, stdout.as_str()), (Some(2), ""));
    assert_eq!(
        stderr,
        "error EMU006: target 'esp32s3' needs '--firmware <file>'\n"
    );
}

/// `serve` of both ESP32 targets in a folder with empty stand-ins for QEMU
/// and the ROMs: (target, exit code, stdout, stderr).
fn serve_both(dir: &Path, firmware: &str) -> Vec<(&'static str, Option<i32>, String, String)> {
    ["esp32s3", "esp32"]
        .into_iter()
        .map(|target| {
            let args = ["serve", "--target", target, "--firmware", firmware];
            let (code, stdout, stderr) = finish(spawn_in(dir, &args));
            (target, code, stdout, stderr)
        })
        .collect()
}

#[test]
fn elf_firmware_is_emu018_and_names_the_flash_image() {
    // emu#062 R1, both targets; also with the size of a flash image.
    let dir = temp_dir("esp-elf");
    touch(&dir, &[PROGRAM, ROM, classic::ROMS[0], classic::ROMS[1]]);
    let mut elf = b"\x7fELF\x01\x01\x01".to_vec();
    std::fs::write(dir.join("short.elf"), &elf).unwrap();
    elf.resize(4 << 20, 0);
    std::fs::write(dir.join("demo.elf"), &elf).unwrap();
    let results = ["short.elf", "demo.elf"].map(|name| (name, serve_both(&dir, name)));
    std::fs::remove_dir_all(&dir).unwrap();
    for (name, runs) in results {
        for (target, code, stdout, stderr) in runs {
            assert_eq!((code, stdout.as_str()), (Some(1), ""), "{target}");
            assert_eq!(
                stderr,
                format!(
                    "error EMU018: firmware '{name}' is an ELF file; target '{target}' \
                     needs the flash image (.bin)\n"
                )
            );
        }
    }
}

#[test]
fn unreadable_firmware_is_emu018_with_the_system_error() {
    // emu#062 R2: missing file; a folder opens on Linux but cannot be read.
    let dir = temp_dir("esp-unreadable");
    touch(&dir, &[PROGRAM, ROM, classic::ROMS[0], classic::ROMS[1]]);
    std::fs::create_dir(dir.join("folder")).unwrap();
    let reason = std::fs::File::open(dir.join("missing.bin")).unwrap_err();
    let missing = serve_both(&dir, "missing.bin");
    let folder = serve_both(&dir, "folder");
    std::fs::remove_dir_all(&dir).unwrap();
    for (target, code, stdout, stderr) in missing {
        assert_eq!((code, stdout.as_str()), (Some(1), ""), "{target}");
        assert_eq!(
            stderr,
            format!("error EMU018: firmware 'missing.bin' cannot be read: {reason}\n")
        );
    }
    for (target, code, stdout, stderr) in folder {
        assert_eq!((code, stdout.as_str()), (Some(1), ""), "{target}");
        assert!(
            stderr.starts_with("error EMU018: firmware 'folder' cannot be read: "),
            "{stderr}"
        );
    }
}

#[test]
fn invalid_flash_image_is_emu018() {
    // R9 (EMU018, see decisions): checked before QEMU starts, so empty
    // stand-ins for QEMU and ROM are enough.
    let dir = temp_dir("esp-image");
    touch(&dir, &[PROGRAM, ROM]);
    let mib = 1 << 20;
    // Valid start: magic 0xE9, chip ID 9 (ESP32-S3) at offset 12.
    let image = |size: usize, magic: u8, chip: u8| {
        let mut bytes = vec![0xFF; size];
        bytes[0] = magic;
        bytes[12] = chip;
        bytes[13] = 0;
        bytes
    };
    // TC-062-1: a missing file has its own text (emu#062 R2), see
    // `unreadable_firmware_is_emu018_with_the_system_error`.
    let cases: [(&str, Vec<u8>); 6] = [
        ("text.bin", b"not firmware\n".to_vec()),
        ("esp32.bin", image(4 * mib, 0xE9, 0)),
        ("nomagic.bin", image(4 * mib, 0x00, 9)),
        ("3mib.bin", image(3 * mib, 0xE9, 9)),
        ("short.bin", vec![0xE9]),
        ("empty.bin", Vec::new()),
    ];
    let mut results = Vec::new();
    for (name, bytes) in &cases {
        std::fs::write(dir.join(name), bytes).unwrap();
        results.push((*name, serve_in(&dir, Some(name))));
    }
    // Positive: a valid start passes the check; the empty QEMU stand-in
    // then cannot start (not EMU018).
    std::fs::write(dir.join("ok.bin"), image(4 * mib, 0xE9, 9)).unwrap();
    let ok = serve_in(&dir, Some("ok.bin"));
    std::fs::remove_dir_all(&dir).unwrap();
    for (name, (code, stdout, stderr)) in results {
        assert_eq!((code, stdout.as_str()), (Some(1), ""), "{name}");
        assert_eq!(
            stderr,
            format!("error EMU018: firmware '{name}' is not a valid ESP32-S3 flash image\n")
        );
    }
    assert_eq!(ok.0, Some(1));
    assert!(!ok.2.contains("EMU018"), "{}", ok.2);
}

#[test]
fn list_targets_status_follows_the_build() {
    let dir = temp_dir("esp-list");
    let status = |dir: &Path| {
        let output = Command::new(env!("CARGO_BIN_EXE_lohuwika-emu"))
            .current_dir(dir)
            .arg("list-targets")
            .output()
            .unwrap();
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .find(|line| line.starts_with("esp32s3"))
            .unwrap()
            .to_string()
    };
    let before = status(&dir);
    touch(&dir, &[PROGRAM]);
    let program_only = status(&dir);
    touch(&dir, &[ROM]);
    let after = status(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    // TC-007-1: wider id and emulator columns since rtl_verilator (emu#008)
    // is listed; the status words are unchanged.
    // TC-018-1: QEMU alone is `available`; the ROM comes at the first start
    // (emu#018 R10).
    let line =
        |status: &str| format!("esp32s3        ESP32-S3                  QEMU       {status}");
    assert_eq!(before, line("not built"));
    assert_eq!(program_only, line("available"));
    assert_eq!(after, line("available"));
}

// ---------------------------------------------------------------- QEMU

// R10: QEMU and the examples build only on Linux here (scripts/build-qemu.sh);
// on Windows and macOS the fast tests above check the EMU008 text.

#[cfg(target_os = "linux")]
mod speed_medium {
    use std::process::Child;

    use super::client::{Client, Got, STEP};
    use super::*;
    use lohuwika_emu_bridge::protocol::{Encoding, Message, Polarity, StopReason, Uart};

    const US: u64 = 1_000_000;
    const MS: u64 = 1_000_000_000;

    #[test]
    fn built_rom_has_the_pinned_hash() {
        // emu#018 R10: the ROM of the QEMU build (pinned source) equals the
        // download that `lohuwika-emu` pins for the package.
        let rom = root().join("downloads/esp32/qemu/share/qemu/esp32s3_rev0_rom.bin");
        assert_eq!(
            lohuwika_emu_bridge::rom::file_sha256(&rom).unwrap(),
            lohuwika_emu_bridge::rom::ROM_SHA256
        );
    }
    /// Longest horizon of one `advance`: 20 ms take well under 1 s on the
    /// host, inside the client's 10 s per message.
    const CHUNK: u64 = 20 * MS;
    // TC-052-3: the runs of this file end 20 ms later (80 and 75 ms instead of
    // 60 and 55 ms): the ROM log now takes its line time (emu#052), so the
    // firmware starts about 19 ms later. Limits and tolerances unchanged.

    fn firmware(name: &str) -> String {
        format!("downloads/examples/esp32s3/{name}.bin")
    }

    /// Runs `serve` for `firmware`; returns the process and a connected
    /// client after the handshake with `capabilities`.
    fn serve(firmware: &str, capabilities: &[&str]) -> (Child, Client) {
        let mut child = spawn_in(
            &root(),
            &[
                "serve",
                "--target",
                "esp32s3",
                "--firmware",
                firmware,
                "--encoding",
                "json",
            ],
        );
        let Ok(spec) = common::read_listening(&mut child) else {
            let (code, _, stderr) = finish(child);
            panic!("serve did not start (exit {code:?}): {stderr}");
        };
        let mut client = Client::connect(&spec, Encoding::Json);
        let hello = client.hello_with(capabilities);
        // The endpoint offers all; agreed are those in `capabilities`.
        // Test-Change TC-028-2: `power` offered too (emu#028 R1).
        // Test-Change TC-047-2: and `sample` (emu#047 R1).
        assert_eq!(hello.capabilities, ["power", "pwm", "sample", "uart"]);
        (child, client)
    }

    /// Ends the session with `bye`; returns the stderr of `serve`.
    fn close(mut client: Client, child: Child) -> String {
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{stderr}");
        stderr
    }

    /// Output events of `advance` steps (at most `CHUNK` each) from `*t_acc`
    /// up to `end`.
    fn run(client: &mut Client, t_acc: &mut u64, end: u64) -> Vec<Message> {
        run_in_steps(client, t_acc, end, CHUNK)
    }

    /// Like [`run`] with horizons of at most `step` ps.
    fn run_in_steps(client: &mut Client, t_acc: &mut u64, end: u64, step: u64) -> Vec<Message> {
        let mut events = Vec::new();
        while *t_acc < end {
            let step = client.advance((*t_acc + step).min(end)).unwrap();
            for message in step {
                match message {
                    Message::Stopped { at, .. } => *t_acc = at,
                    other => events.push(other),
                }
            }
        }
        events
    }

    fn run_to(client: &mut Client, end: u64) -> Vec<Message> {
        run(client, &mut 0, end)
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

    /// TX bytes `(t, byte)` of `app_main` (after the ROM banner, which ends
    /// with "\r\n").
    fn uart_bytes(events: &[Message]) -> Vec<(u64, u8)> {
        let all: Vec<(u64, u8)> = events
            .iter()
            .filter_map(|message| match message {
                Message::Uart(uart) => Some(uart.data.iter().map(|byte| (uart.t, *byte))),
                _ => None,
            })
            .flatten()
            .collect();
        let entry = all
            .windows(2)
            .rposition(|pair| pair[0].1 == b'\r' && pair[1].1 == b'\n')
            .map_or(0, |n| n + 2);
        all[entry..].to_vec()
    }

    /// Child processes of `pid` (Linux `/proc`).
    fn children(pid: u32) -> Vec<u32> {
        let tasks = std::fs::read_dir(format!("/proc/{pid}/task")).unwrap();
        tasks
            .map(|task| {
                let path = task.unwrap().path().join("children");
                std::fs::read_to_string(path).unwrap_or_default()
            })
            .flat_map(|text| {
                text.split_whitespace()
                    .map(|n| n.parse().unwrap())
                    .collect::<Vec<u32>>()
            })
            .collect()
    }

    #[test]
    fn serve_starts_and_stops_qemu() {
        // R1
        let output = Command::new(env!("CARGO_BIN_EXE_lohuwika-emu"))
            .current_dir(root())
            .arg("list-targets")
            .output()
            .unwrap();
        // TC-007-1: wider id and emulator columns since rtl_verilator (emu#008)
        // is listed; the status words are unchanged.
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains("esp32s3        ESP32-S3                  QEMU       available\n")
        );
        let (child, mut client) = serve(&firmware("blink"), &[]);
        let qemu = children(child.id());
        assert_eq!(qemu.len(), 1, "one QEMU child");
        let cmdline = std::fs::read_to_string(format!("/proc/{}/cmdline", qemu[0])).unwrap();
        assert!(cmdline.contains("qemu-system-xtensa"), "{cmdline}");
        client.pinmap_modes("esp32s3", &[("GPIO2", "out")]);
        close(client, child);
        assert!(
            !Path::new(&format!("/proc/{}", qemu[0])).exists(),
            "QEMU process left over"
        );
    }

    #[test]
    fn qemu_ends_when_the_client_drops_during_advance() {
        // C2: `idle` has no event; the run to 1000 s takes about 40 s on the
        // host (idle cores skip time), the client goes away right after
        // `advance`.
        let (child, mut client) = serve(&firmware("idle"), &[]);
        let qemu = children(child.id());
        client.pinmap_modes("esp32s3", &[("GPIO4", "out")]);
        client.send(&Message::Advance {
            until: 1_000_000 * MS,
        });
        let dropped = std::time::Instant::now();
        drop(client);
        let gone = loop {
            if !Path::new(&format!("/proc/{}", qemu[0])).exists() {
                break Some(dropped.elapsed());
            }
            if dropped.elapsed() > std::time::Duration::from_secs(5) {
                break None;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        let (code, _, stderr) = finish(child);
        assert!(gone.is_some(), "QEMU still runs 5 s after the drop");
        assert_eq!(code, Some(1), "{stderr}");
        assert!(
            stderr.ends_with("error EMU027: connection closed by the client without 'bye'\n"),
            "{stderr}"
        );
    }

    /// Edges of `blink` on GPIO2 up to 80 ms, `advance` horizons of at most
    /// `step` ps.
    fn blink_edges(step: u64) -> (Vec<(u64, u8)>, String) {
        let (child, mut client) = serve(&firmware("blink"), &[]);
        client.pinmap_modes("esp32s3", &[("GPIO2", "out")]);
        let events = run_in_steps(&mut client, &mut 0, 80 * MS, step);
        let stderr = close(client, child);
        (edges(&events, "GPIO2"), stderr)
    }

    #[test]
    fn blink_toggles_gpio2_every_millisecond() {
        // R5: edges at n x 1 ms within 10 us. The firmware starts after the
        // boot (about 51 ms), at the next whole millisecond (decision: the
        // edges are counted from there, not from 1 ms).
        let (edges, stderr) = blink_edges(CHUNK);
        assert!(edges.len() >= 10, "{edges:?}");
        for (t, _) in &edges {
            let offset = t % MS;
            assert!(
                offset <= 10 * US,
                "edge at {t} ps: {offset} ps after the ms"
            );
        }
        for (n, pair) in edges.windows(2).enumerate() {
            assert_eq!(pair[1].0 / MS - pair[0].0 / MS, 1, "edge {n}: {edges:?}");
            assert_ne!(pair[0].1, pair[1].1, "levels alternate: {edges:?}");
        }
        assert_eq!(edges[0].1, 1, "first edge rising");
        // The ROM banner on the unmapped UART0 TX pin (EMU014, once).
        assert_eq!(
            stderr,
            "warning EMU014: pin GPIO43 is not mapped, change ignored\n"
        );
    }

    #[test]
    fn events_do_not_depend_on_the_step_size() {
        // Determinism across horizons: the stop at each `until` must not
        // change the guest (patch 0004: fixed turns of the two cores).
        let (reference, _) = blink_edges(CHUNK);
        assert!(!reference.is_empty());
        for step in [80 * MS, 7_300 * US, 999 * US] {
            assert_eq!(blink_edges(step).0, reference, "step {step} ps");
        }
    }

    #[test]
    fn quiet_horizon_then_backward_or_same_advance_is_p0010() {
        // C10: no edge before 0.5 ms (still in the ROM), `stopped` exactly
        // there; a lower `until` is the draft's error. DRAFT.md section 7
        // also refuses `until` equal to `t_acc` (the ticket's "allowed" is
        // open for Henry, see decisions).
        for until in [400_000_000, 500_000_000] {
            let (child, mut client) = serve(&firmware("blink"), &[]);
            client.pinmap_modes("esp32s3", &[("GPIO2", "out")]);
            let step = client.advance(500_000_000).unwrap();
            assert_eq!(
                step,
                [Message::Stopped {
                    at: 500_000_000,
                    reason: StopReason::Horizon
                }]
            );
            client.send(&Message::Advance { until });
            let (code, text) = client.expect_error(STEP);
            assert_eq!(code, "P0010");
            assert_eq!(
                text,
                "invalid value for 'until' in 'advance': must be greater than 500000000"
            );
            let (code, _, _) = finish(child);
            assert_eq!(code, Some(1));
        }
    }

    /// All output events of `firmware` up to `end` (no inputs).
    fn event_list(
        firmware: &str,
        capabilities: &[&str],
        pins: &[(&str, &str)],
        end: u64,
    ) -> Vec<Message> {
        let (child, mut client) = serve(firmware, capabilities);
        client.pinmap_modes("esp32s3", pins);
        let events = run_to(&mut client, end);
        close(client, child);
        events
    }

    /// C24: the same firmware twice, same events.
    fn assert_identical(name: &str, capabilities: &[&str], pins: &[(&str, &str)]) {
        let first = event_list(&firmware(name), capabilities, pins, 80 * MS);
        assert!(!first.is_empty(), "{name}");
        let second = event_list(&firmware(name), capabilities, pins, 80 * MS);
        assert_eq!(first, second, "{name}");
    }

    #[test]
    fn blink_runs_are_identical() {
        assert_identical("blink", &[], &[("GPIO2", "out")]);
    }

    #[test]
    fn ledc_runs_are_identical() {
        assert_identical("ledc", &["pwm"], &[("GPIO4", "out")]);
    }

    #[test]
    fn uart_echo_runs_are_identical() {
        // ROM banner and '<' '>' on GPIO43.
        assert_identical("uart_echo", &["uart"], &[("GPIO43", "out")]);
    }

    /// R6: 13 bit, APB 80 MHz, divider 1.953125: 5000 Hz, duty 50 %. One
    /// timer tick is 1.953125 / 80 MHz = 24414 ps.
    const LEDC_PERIOD: u64 = 200 * US;
    const LEDC_HIGH: u64 = 100 * US;
    const LEDC_TICK: u64 = 24_414;

    #[test]
    fn ledc_is_one_pwm_message_with_period_and_duty() {
        let (child, mut client) = serve(&firmware("ledc"), &["pwm"]);
        client.pinmap_modes("esp32s3", &[("GPIO4", "out")]);
        let events = run_to(&mut client, 80 * MS);
        close(client, child);
        let pwms: Vec<_> = events
            .iter()
            .filter_map(|message| match message {
                Message::Pwm(pwm) => Some(pwm.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(pwms.len(), 1, "{events:?}");
        let pwm = &pwms[0];
        assert_eq!((pwm.pin.as_str(), pwm.channel.as_str()), ("GPIO4", "ledc0"));
        assert_eq!(pwm.polarity, Polarity::High);
        assert!(
            pwm.period_ps.abs_diff(LEDC_PERIOD) <= LEDC_TICK,
            "period {} ps, expected {LEDC_PERIOD} ps (5000 Hz)",
            pwm.period_ps
        );
        assert!(
            pwm.high_ps.abs_diff(LEDC_HIGH) <= LEDC_TICK,
            "high time {} ps, expected {LEDC_HIGH} ps (50 %)",
            pwm.high_ps
        );
        assert!(edges(&events, "GPIO4").is_empty(), "{events:?}");
    }

    #[test]
    fn ledc_without_pwm_capability_is_edges() {
        // R6 "or as edges": the engine did not agree to `pwm`.
        let (child, mut client) = serve(&firmware("ledc"), &[]);
        client.pinmap_modes("esp32s3", &[("GPIO4", "out")]);
        let events = run_to(&mut client, 80 * MS);
        close(client, child);
        // From the first edge, three periods.
        let all = edges(&events, "GPIO4");
        assert!(!all.is_empty(), "{events:?}");
        let start = all[0].0;
        let edges: Vec<_> = all
            .into_iter()
            .filter(|(t, _)| *t <= start + 3 * LEDC_PERIOD)
            .collect();
        assert_eq!(edges.len(), 7, "{edges:?}");
        for (n, (t, level)) in edges.iter().enumerate() {
            let k = n as u64 / 2;
            let expected = start + k * LEDC_PERIOD + if n % 2 == 1 { LEDC_HIGH } else { 0 };
            assert!(
                t.abs_diff(expected) <= LEDC_TICK,
                "edge {n} at {t} ps, expected {expected} ps"
            );
            assert_eq!(*level, u8::from(n % 2 == 0), "edge {n}");
        }
    }

    /// Bit time of 115200 baud from APB 80 MHz: divider 694 + 7/16
    /// (ESP-IDF's rounding), 694.4375 / 80 MHz = 8680469 ps, baud
    /// 1e12 / 8680469 = 115201 (rounded).
    const BIT: u64 = 8_680_469;
    /// R7: exact bit time 1 / 115200 s, tolerance 1 us per byte.
    const BIT_EXACT: u64 = 8_680_556;

    /// `uart_echo`: runs until `>`, with one engine byte `lost` 500 us
    /// after `<` (receiver off), then sends `echo` from `>` + 2 ms back to
    /// back and runs 10 ms more. TX bytes and stderr.
    fn uart_echo(lost: u8, echo: &[u8]) -> (Vec<(u64, u8)>, String) {
        let (child, mut client) = serve(&firmware("uart_echo"), &["uart"]);
        client.pinmap_modes("esp32s3", &[("GPIO43", "out"), ("GPIO44", "in")]);
        let input = |client: &mut Client, t: u64, data: &[u8]| {
            client.send(&Message::Uart(Uart {
                t,
                pin: "GPIO44".to_string(),
                baud: 115_200,
                format: "8N1".to_string(),
                data: data.to_vec(),
            }));
        };
        let mut t_acc = 0;
        let mut events = Vec::new();
        let tx = |events: &[Message], byte: u8| {
            uart_bytes(events)
                .iter()
                .find(|(_, b)| *b == byte)
                .map(|(t, _)| *t)
        };
        // Single `advance` steps: each TX byte stops the run (early stop).
        let mut until_tx = |client: &mut Client, events: &mut Vec<Message>, byte: u8| {
            while tx(events, byte).is_none() {
                for message in client.advance(t_acc + CHUNK).unwrap() {
                    match message {
                        Message::Stopped { at, .. } => t_acc = at,
                        other => events.push(other),
                    }
                }
            }
        };
        until_tx(&mut client, &mut events, b'<');
        // Receiver off from before '<' until about 1 ms after its end.
        input(&mut client, tx(&events, b'<').unwrap() + 500 * US, &[lost]);
        until_tx(&mut client, &mut events, b'>');
        let start = tx(&events, b'>').unwrap() + 2 * MS;
        assert!(start > t_acc, "test bug: input before t_acc");
        input(&mut client, start, echo);
        events.extend(run(&mut client, &mut t_acc, start + 10 * MS));
        let stderr = close(client, child);
        for message in &events {
            if let Message::Uart(uart) = message {
                assert_eq!((uart.pin.as_str(), uart.format.as_str()), ("GPIO43", "8N1"));
            }
        }
        (uart_bytes(&events), stderr)
    }

    #[test]
    fn uart_echo_returns_bytes_at_the_bit_time() {
        // C13, C14
        let (bytes, stderr) = uart_echo(b'x', b"ABC");
        let text: Vec<u8> = bytes.iter().map(|(_, b)| *b).collect();
        assert_eq!(text, b"<>ABC", "{bytes:?}");
        // The echo goes out back to back: one frame (10 bits) apart.
        for pair in bytes[2..].windows(2) {
            let gap = pair[1].0 - pair[0].0;
            assert!(
                gap.abs_diff(10 * BIT_EXACT) <= US,
                "byte gap {gap} ps, expected {} ps",
                10 * BIT_EXACT
            );
            assert_eq!(gap, 10 * BIT, "divider 694 + 7/16");
        }
        assert_eq!(
            stderr,
            "warning EMU013: UART RX byte 0x78 dropped, receiver disabled\n"
        );
    }

    #[test]
    fn uart_baud_is_the_one_of_the_divider() {
        let (child, mut client) = serve(&firmware("uart_echo"), &["uart"]);
        client.pinmap_modes("esp32s3", &[("GPIO43", "out")]);
        let events = run_to(&mut client, 80 * MS);
        close(client, child);
        let bauds: Vec<u64> = events
            .iter()
            .filter_map(|message| match message {
                Message::Uart(uart) if uart.data == b"<" => Some(uart.baud),
                _ => None,
            })
            .collect();
        assert_eq!(bauds, [(1_000_000_000_000 + BIT / 2) / BIT]);
        assert_eq!(bauds, [115_201]);
    }

    #[test]
    fn idle_ledc_without_channel_and_unmodelled_write() {
        // The timer runs, the channel is never started: no PWM, no edge on
        // GPIO4. One RMT write: EMU017 once. No event at all: the runs end
        // at the horizon (firmware idles in FreeRTOS).
        let (child, mut client) = serve(&firmware("idle"), &["pwm"]);
        client.pinmap_modes("esp32s3", &[("GPIO4", "out")]);
        let events = run_to(&mut client, 80 * MS);
        let stderr = close(client, child);
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(
            stderr,
            "warning EMU014: pin GPIO43 is not mapped, change ignored\n\
             warning EMU017: write to unmodelled register 0x600160c0 ignored\n"
        );
    }

    #[test]
    fn guest_crash_is_emu010_without_leftover_process() {
        // Edge case "guest crash": abort() resets the chip, QEMU runs with
        // -no-reboot and exits during `advance`.
        let (child, mut client) = serve(&firmware("panic"), &[]);
        let qemu = children(child.id());
        client.pinmap_modes("esp32s3", &[("GPIO2", "out")]);
        let mut t_acc = 0;
        let mut got = Vec::new();
        'run: while t_acc < 2_000 * MS {
            client.send(&Message::Advance {
                until: t_acc + CHUNK,
            });
            loop {
                match client.recv(STEP) {
                    Got::Message(Message::Stopped { at, .. }) => {
                        t_acc = at;
                        continue 'run;
                    }
                    Got::Message(message) => got.push(message),
                    Got::Closed => break 'run,
                    other => panic!("{other:?} after {got:?}"),
                }
            }
        }
        let (code, stdout, stderr) = finish(child);
        // TC-010-1: the reason comes as `bye` `P0014` (emu#010).
        assert_eq!(
            got.pop(),
            Some(Message::Bye(
                lohuwika_emu_bridge::protocol::ByeReason::Error {
                    code: "P0014".to_string(),
                    text: format!(
                        "endpoint error: EMU010: '{PROGRAM}' exited with code 0 during the run"
                    ),
                }
            ))
        );
        assert_eq!(edges(&got, "GPIO2").len(), 1, "{got:?}");
        assert_eq!((code, stdout.as_str()), (Some(1), ""));
        assert_eq!(
            stderr,
            format!(
                "warning EMU014: pin GPIO43 is not mapped, change ignored\n\
                 error EMU010: '{PROGRAM}' exited with code 0 during the run\n"
            )
        );
        assert!(
            !Path::new(&format!("/proc/{}", qemu[0])).exists(),
            "QEMU process left over"
        );
    }

    /// Time (us) after `name` in the UART log of the power example
    /// (`S <us>`, `W <us>`, `C <us>`; esp_rom_printf ends lines with
    /// "\r\n").
    fn logged_us(events: &[Message], name: char) -> u64 {
        let text: Vec<u8> = events
            .iter()
            .filter_map(|message| match message {
                Message::Uart(uart) => Some(uart.data.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        let text = String::from_utf8_lossy(&text);
        text.lines()
            .find_map(|line| line.strip_prefix(&format!("{name} ")))
            .unwrap_or_else(|| panic!("no '{name}' in the UART log: {text:?}"))
            .trim()
            .parse()
            .unwrap()
    }

    fn power_time(trace: &[String], index: usize) -> u64 {
        trace[index].split(' ').next().unwrap().parse().unwrap()
    }

    #[test]
    fn power_states_of_waiti_and_clock() {
        // emu#028 C3, C7, C10: boot clocks, WAITI idle, wake-up, 80 MHz.
        let (child, mut client) = serve(&firmware("power"), &["power", "uart"]);
        client.pinmap_modes("esp32s3", &[("GPIO43", "out")]);
        // Test-Change TC-053-3: 45 ms instead of 55 ms, the boot is about 10 ms
        // shorter with CCOUNT at the CPU clock (emu#053); same messages.
        // Test-Change TC-052-4: 65 ms, the boot log takes its line time
        // (emu#052), about 19 ms more; same messages.
        let events = run_to(&mut client, 65 * MS);
        close(client, child);
        let trace = common::power_lines(&events);
        let expected = include_str!("traces/esp32s3_power.power");
        common::check_power_trace(&trace, expected).unwrap();
        // C10: idle at the WAITI, right after the timer read before it
        // (1 us resolution of esp_timer).
        let sleep = logged_us(&events, 'S') * US;
        let idle = power_time(&trace, 6);
        assert!(sleep <= idle && idle < sleep + US, "{sleep} {idle}");
        // Wake-up before the timer read after it; between them only the
        // tick interrupt (under 10 us).
        let wake = logged_us(&events, 'W') * US;
        let active = power_time(&trace, 7);
        assert!(
            active <= wake + US && wake < active + 10 * US,
            "{wake} {active}"
        );
        // C3: the clock change within 1 us of the timer read after it.
        let clock = logged_us(&events, 'C') * US;
        let changed = power_time(&trace, 8);
        assert!(
            changed <= clock + US && clock < changed + US,
            "{clock} {changed}"
        );
        // C7: the trace check sees one swapped state.
        let swapped = expected.replacen("cpu idle", "cpu active", 1);
        assert_eq!(
            common::check_power_trace(&trace, &swapped),
            Err(format!(
                "power message 6: got '{}', expected '* cpu active'",
                trace[6]
            ))
        );
    }

    #[test]
    fn engine_without_power_gets_no_power_message() {
        // emu#028 C2: same firmware, `power` not agreed (QEMU gets no
        // `power 1`).
        let (child, mut client) = serve(&firmware("power"), &["uart"]);
        client.pinmap_modes("esp32s3", &[("GPIO43", "out")]);
        let events = run_to(&mut client, 75 * MS);
        close(client, child);
        assert_eq!(common::power_lines(&events), Vec::<String>::new());
        assert!(logged_us(&events, 'C') > 0);
    }
}

// emu#023: EN, strapping pins, upload (its `speed_medium` tests run in the
// CI job `emulators` with this file).
#[cfg(target_os = "linux")]
#[path = "esp32/upload.rs"]
mod upload;

// emu#038: GPIO32 to GPIO48 as plain outputs (`speed_medium` tests, CI job
// `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/bank1.rs"]
mod bank1;

// emu#040: UART pins through the GPIO matrix (`speed_medium` tests, CI job
// `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/route.rs"]
mod route;

// emu#044: writes to GPIOs the ESP32 does not have (`speed_medium` tests, CI
// job `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/missing_pins.rs"]
mod missing_pins;

// emu#020: demo firmware of the product example (`speed_medium` tests, CI
// job `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/demo.rs"]
mod demo;

// emu#046: every GPIO is an input, GPIO interrupts (`speed_medium` tests, CI
// job `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/gpio_in.rs"]
mod gpio_in;

// emu#047: one-shot ADC (`speed_medium` tests, CI job `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/adc.rs"]
mod adc;

// Validation suite (emu#045): pin functions against the datasheet table,
// module against bare chip, memory sizes.
#[path = "esp32/validation_pins.rs"]
mod validation_pins;

// Validation suite (emu#045): firmware at run time (heap, NVS wear, ISR and
// serial output, compute limits, start-up).
#[path = "esp32/validation_runtime.rs"]
mod validation_runtime;

// emu#063: light and deep sleep of the ESP32-S3 (`speed_medium` tests, CI job
// `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/sleep.rs"]
mod sleep;

// emu#079: every pin function of the chip matrix (`speed_medium` tests, CI job
// `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/matrix.rs"]
mod matrix;
// emu#097: edge cases of the I2C master model (address NACK without ack
// check, END, ESP32 stop hold).
#[cfg(target_os = "linux")]
#[path = "esp32/i2c_wire.rs"]
mod i2c_wire;

// emu#098: 8 and 16 bit access to the SPI2 registers (`speed_medium` tests,
// CI job `emulators`).
#[cfg(target_os = "linux")]
#[path = "esp32/spi_bytes.rs"]
mod spi_bytes;

// Memory limits and NVS retention per chip matrix (emu#080).
#[path = "esp32/memory_matrix.rs"]
mod memory_matrix;
