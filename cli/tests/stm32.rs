// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Targets `stm32f4` and `stm32g0` (emu#007) through `lohuwika-emu serve`:
//! Renode with the platform files, models and endpoint of `renode/`, the
//! example firmware of `examples/stm32/`, protocol. Needs
//! `sh scripts/fetch-stm32.sh` and `sh scripts/build-examples-stm32.sh`;
//! without them the tests fail with the `EMU008` text (R10), they are not
//! skipped.
//!
//! Times: 16 MHz HSI. The examples start their timer about 750 ns after
//! reset (startup code and register writes).

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "../../bridge/tests/client/mod.rs"]
mod client;

use std::path::{Path, PathBuf};
use std::process::Command;

mod common;

use common::{finish, spawn_in};

#[cfg(not(windows))]
const PROGRAM: &str = "downloads/renode/renode";
#[cfg(windows)]
const PROGRAM: &str = "downloads/renode/renode.exe";
const DEPS: &str = "downloads/renode/Renode.deps.json";
const CHIPS: [&str; 2] = ["stm32f4", "stm32g0"];
const SCRIPTS_ENV: &str = "LOHUWIKA_EMU_RENODE_SCRIPTS";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Empty folder for one test.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lohuwika-emu-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `files` with `content` below `dir`.
fn write(dir: &Path, files: &[&str], content: &str) {
    for file in files {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
}

/// Stand-in for a fetched Renode of `version` (not startable).
fn fake_renode(dir: &Path, version: &str) {
    write(dir, &[PROGRAM], "");
    write(
        dir,
        &[DEPS],
        &format!("{{\"libraries\": {{\"Renode/{version}\": {{}}}}}}\n"),
    );
}

/// Exit code, stdout, stderr of `serve --target <chip> ...` in `dir`.
fn serve_in(dir: &Path, chip: &str, firmware: Option<&str>) -> (Option<i32>, String, String) {
    let mut args = vec!["serve", "--target", chip];
    if let Some(firmware) = firmware {
        args.extend(["--firmware", firmware]);
    }
    finish(spawn_in(dir, &args))
}

// ---------------------------------------------------------------- fast

#[test]
fn missing_renode_is_emu008() {
    // C2, C20: empty folder, nothing fetched.
    let dir = temp_dir("stm32-fetch");
    for chip in CHIPS {
        let (code, stdout, stderr) = serve_in(&dir, chip, Some("blink.elf"));
        assert_eq!((code, stdout.as_str()), (Some(1), ""), "{chip}");
        assert_eq!(
            stderr,
            format!(
                "error EMU008: target '{chip}' needs '{PROGRAM}'; run scripts/fetch-stm32.sh\n"
            )
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn missing_firmware_option_is_emu006() {
    for chip in CHIPS {
        let (code, stdout, stderr) = serve_in(&root(), chip, None);
        assert_eq!((code, stdout.as_str()), (Some(2), ""));
        assert_eq!(
            stderr,
            format!("error EMU006: target '{chip}' needs '--firmware <file>'\n")
        );
    }
}

#[test]
fn other_renode_version_is_emu020() {
    // C21: checked before Renode starts.
    let dir = temp_dir("stm32-version");
    fake_renode(&dir, "1.16.0");
    let (code, stdout, stderr) = serve_in(&dir, "stm32f4", Some("blink.elf"));
    // Positive: the pinned version passes; the firmware check comes next.
    fake_renode(&dir, "1.17.1");
    let pinned = serve_in(&dir, "stm32f4", Some("blink.elf"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert_eq!(
        stderr,
        "error EMU020: Renode 1.16.0 found, 1.17.1 pinned; run scripts/fetch-stm32.sh\n"
    );
    assert_eq!(
        pinned.2,
        "error EMU019: firmware 'blink.elf' not found or not an ARM ELF\n"
    );
}

#[test]
fn invalid_firmware_is_emu019() {
    // C12 (first part): missing file and text file, before Renode starts.
    let dir = temp_dir("stm32-firmware");
    fake_renode(&dir, "1.17.1");
    write(&dir, &["notes.txt"], "not firmware\n");
    for chip in CHIPS {
        for name in ["nope.elf", "notes.txt"] {
            let (code, stdout, stderr) = serve_in(&dir, chip, Some(name));
            assert_eq!((code, stdout.as_str()), (Some(1), ""), "{chip} {name}");
            assert_eq!(
                stderr,
                format!("error EMU019: firmware '{name}' not found or not an ARM ELF\n")
            );
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Smallest ARM ELF the firmware check accepts: header, `.shstrtab` and
/// `.ARM.attributes` with `Tag_CPU_arch` = `arch` (13: Cortex-M4, 12:
/// Cortex-M0+). Not runnable.
fn arm_elf(arch: u8) -> Vec<u8> {
    let names = b"\0.shstrtab\0.ARM.attributes\0";
    let file = [1u8, 7, 0, 0, 0, 6, arch];
    let mut attributes = vec![b'A'];
    attributes.extend_from_slice(&((4 + 6 + file.len()) as u32).to_le_bytes());
    attributes.extend_from_slice(b"aeabi\0");
    attributes.extend_from_slice(&file);
    let mut data = vec![0u8; 52];
    data[..6].copy_from_slice(b"\x7fELF\x01\x01");
    data[18..20].copy_from_slice(&40u16.to_le_bytes());
    let names_at = data.len();
    data.extend_from_slice(names);
    let attributes_at = data.len();
    data.extend_from_slice(&attributes);
    let sections = data.len() as u32;
    data[32..36].copy_from_slice(&sections.to_le_bytes());
    data[46..48].copy_from_slice(&40u16.to_le_bytes());
    data[48..50].copy_from_slice(&3u16.to_le_bytes());
    data[50..52].copy_from_slice(&1u16.to_le_bytes());
    for (name, offset, size) in [
        (0u32, 0, 0),
        (1, names_at, names.len()),
        (11, attributes_at, attributes.len()),
    ] {
        let mut entry = [0u8; 40];
        entry[..4].copy_from_slice(&name.to_le_bytes());
        entry[16..20].copy_from_slice(&(offset as u32).to_le_bytes());
        entry[20..24].copy_from_slice(&(size as u32).to_le_bytes());
        data.extend_from_slice(&entry);
    }
    data
}

/// Temp folder with a stand-in Renode 1.17.1 and `f4.elf`, `g0.elf` that
/// pass the firmware check. The path is the one `serve` sees as its
/// working directory.
fn lookup_dir(name: &str) -> PathBuf {
    let dir = temp_dir(name);
    #[cfg(not(windows))]
    let dir = dir.canonicalize().unwrap();
    fake_renode(&dir, "1.17.1");
    std::fs::write(dir.join("f4.elf"), arm_elf(13)).unwrap();
    std::fs::write(dir.join("g0.elf"), arm_elf(12)).unwrap();
    dir
}

/// Exit code, stdout, stderr of `serve --target <chip> --firmware
/// <firmware>` in `dir`, with `LOHUWIKA_EMU_RENODE_SCRIPTS` = `scripts` or
/// unset.
fn serve_scripts(
    dir: &Path,
    scripts: Option<&Path>,
    chip: &str,
    firmware: &str,
) -> (Option<i32>, String, String) {
    let mut command = scripts_command(Path::new(env!("CARGO_BIN_EXE_lohuwika-emu")), dir, scripts);
    command.args(["serve", "--target", chip, "--firmware", firmware]);
    finish(command.spawn().unwrap())
}

/// `program` in `cwd` with piped output and `LOHUWIKA_EMU_RENODE_SCRIPTS` =
/// `scripts` or unset.
fn scripts_command(program: &Path, cwd: &Path, scripts: Option<&Path>) -> Command {
    let mut command = Command::new(program);
    command
        .current_dir(cwd)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    match scripts {
        Some(scripts) => command.env(SCRIPTS_ENV, scripts),
        None => command.env_remove(SCRIPTS_ENV),
    };
    command
}

/// `renode/` next to the test binary of `lohuwika-emu`.
fn next_to_program() -> PathBuf {
    let program = Path::new(env!("CARGO_BIN_EXE_lohuwika-emu"));
    #[cfg(not(windows))]
    let program = program.canonicalize().unwrap();
    program.parent().unwrap().join("renode")
}

#[test]
fn missing_platform_files_are_emu091_before_renode_starts() {
    // emu#081 C4: no `renode/` next to the program or in the working
    // directory. The stand-in Renode cannot start, so EMU091 also shows
    // that Renode was not started.
    let dir = lookup_dir("stm32-lookup-none");
    let result = serve_scripts(&dir, None, "stm32f4", "f4.elf");
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        result,
        (
            Some(1),
            String::new(),
            format!(
                "error EMU091: renode platform files not found; searched: {}, {}\n",
                next_to_program().display(),
                dir.join("renode").display()
            )
        )
    );
}

#[test]
fn missing_env_folder_is_emu091_without_fallback_to_the_working_directory() {
    // emu#081 C5: `renode/` with all files in the working directory, the
    // env var names a missing folder.
    let dir = lookup_dir("stm32-lookup-env");
    write(
        &dir,
        &[
            "renode/lohuwika.resc",
            "renode/stm32f4.repl",
            "renode/stm32g0.repl",
        ],
        "",
    );
    let missing = dir.join("missing");
    let result = serve_scripts(&dir, Some(&missing), "stm32f4", "f4.elf");
    // Positive: without the env var the working directory is a hit and the
    // start goes on to the (not startable) stand-in Renode.
    let fallback = serve_scripts(&dir, None, "stm32f4", "f4.elf");
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        result,
        (
            Some(1),
            String::new(),
            format!(
                "error EMU091: renode platform files not found; searched: {}\n",
                missing.display()
            )
        )
    );
    assert!(
        fallback.2.starts_with("error EMU009: cannot start '"),
        "{fallback:?}"
    );
}

#[test]
fn folder_without_the_chip_repl_is_emu091_for_that_chip_only() {
    // emu#081 C6: `stm32g0.repl` missing; stm32f4 passes the lookup and
    // reaches the start of the stand-in Renode.
    let dir = lookup_dir("stm32-lookup-repl");
    let scripts = dir.join("scripts");
    write(&scripts, &["lohuwika.resc", "stm32f4.repl"], "");
    let g0 = serve_scripts(&dir, Some(&scripts), "stm32g0", "g0.elf");
    let f4 = serve_scripts(&dir, Some(&scripts), "stm32f4", "f4.elf");
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(
        g0,
        (
            Some(1),
            String::new(),
            format!(
                "error EMU091: renode platform files not found; searched: {}\n",
                scripts.display()
            )
        )
    );
    assert!(f4.2.starts_with("error EMU009: cannot start '"), "{f4:?}");
}

#[test]
fn list_targets_status_follows_the_fetch() {
    let dir = temp_dir("stm32-list");
    let status = |dir: &Path| {
        let output = Command::new(env!("CARGO_BIN_EXE_lohuwika-emu"))
            .current_dir(dir)
            .arg("list-targets")
            .output()
            .unwrap();
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("stm32"))
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let before = status(&dir);
    write(&dir, &[PROGRAM], "");
    let after = status(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    let lines = |status: &str| {
        vec![
            format!("stm32f4        STM32F4                   Renode     {status}"),
            format!("stm32g0        STM32G0                   Renode     {status}"),
        ]
    };
    assert_eq!(before, lines("not built"));
    assert_eq!(after, lines("available"));
}

// ---------------------------------------------------------------- Renode

// R10: the portable Renode release and the examples are fetched and built
// on Linux here; on Windows and macOS the fast tests above check the texts.

/// Copy of the program as `<folder>/lohuwika-emu` (emu#081).
#[cfg(target_os = "linux")]
fn program_copy(folder: &Path) -> PathBuf {
    let program = folder.join("lohuwika-emu");
    common::copy_program(Path::new(env!("CARGO_BIN_EXE_lohuwika-emu")), &program);
    program
}

#[cfg(target_os = "linux")]
#[test]
fn program_copy_starts_while_other_threads_spawn() {
    // emu#104: other test threads start programs while `program_copy` runs.
    // The copy must still start at once, without `Text file busy`.
    common::copies_start_while_other_threads_spawn(&temp_dir("stm32-copy-busy"), &program_copy);
}

#[cfg(target_os = "linux")]
mod speed_medium {
    use std::process::Child;
    use std::time::{Duration, Instant};

    use super::client::{Client, STEP};
    use super::*;
    use lohuwika_emu_bridge::protocol::{Encoding, Message, StopReason, Uart};

    const US: u64 = 1_000_000;
    const MS: u64 = 1_000_000_000;
    /// One timer tick at prescaler 15: 1 us (R2, R3).
    const TICK: u64 = US;
    /// USART2 bit time: BRR 1667 / 16 MHz (R5).
    const BIT: u64 = 104_187_500;

    /// Renode sessions at the same time. All 17 tests at once overload a 4 core
    /// CI runner: Renode then answers an `advance` later than `STEP` (CI run
    /// 2026-12-09, `two_runs_give_identical_event_lists_f4`).
    const RENODE_SLOTS: usize = 2;

    /// Slot of one test; freed on drop, also when the test panics.
    struct Slot;

    static BUSY: std::sync::Mutex<usize> = std::sync::Mutex::new(0);
    static FREED: std::sync::Condvar = std::sync::Condvar::new();

    fn renode_slot() -> Slot {
        let mut busy = BUSY
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while *busy >= RENODE_SLOTS {
            busy = FREED
                .wait(busy)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        *busy += 1;
        Slot
    }

    impl Drop for Slot {
        fn drop(&mut self) {
            let mut busy = BUSY
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            *busy -= 1;
            FREED.notify_one();
        }
    }

    fn firmware(chip: &str, name: &str) -> String {
        let family = chip.trim_start_matches("stm32");
        format!("downloads/examples/stm32/{family}/{name}.elf")
    }

    /// Runs `serve` for `firmware` on `chip`; returns the process and a
    /// connected client after the handshake with `sample` and `uart`.
    fn serve(chip: &str, firmware: &str) -> (Child, Client) {
        serve_with(chip, firmware, &["sample", "uart"])
    }

    /// Like [`serve`], with the engine capabilities `caps`.
    fn serve_with(chip: &str, firmware: &str, caps: &[&str]) -> (Child, Client) {
        let child = spawn_in(
            &root(),
            &[
                "serve",
                "--target",
                chip,
                "--firmware",
                firmware,
                "--encoding",
                "json",
            ],
        );
        handshake(child, caps)
    }

    /// Handshake with the started `serve` process `child`.
    fn handshake(mut child: Child, caps: &[&str]) -> (Child, Client) {
        let Ok(spec) = common::read_listening(&mut child) else {
            let (code, _, stderr) = finish(child);
            panic!("serve did not start (exit {code:?}): {stderr}");
        };
        let mut client = Client::connect(&spec, Encoding::Json);
        let hello = client.hello_with(caps);
        // Test-Change TC-028-2: `power` offered too (emu#028 R1).
        assert_eq!(hello.capabilities, ["power", "sample", "uart"]);
        (child, client)
    }

    /// Ends the session with `bye`; returns the stderr of `serve`.
    fn close(mut client: Client, child: Child) -> String {
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{stderr}");
        stderr
    }

    /// Output events of `advance` steps up to `end`.
    fn run_to(client: &mut Client, end: u64, volts: &dyn Fn(&str) -> f64) -> Vec<Message> {
        let mut events = Vec::new();
        let mut t_acc = 0;
        while t_acc < end {
            let step = client.advance_answering(end, volts).unwrap();
            for message in step {
                match message {
                    Message::Stopped { at, .. } => t_acc = at,
                    other => events.push(other),
                }
            }
        }
        events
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

    fn uart_bytes(events: &[Message]) -> Vec<(u64, u8)> {
        events
            .iter()
            .filter_map(|message| match message {
                Message::Uart(uart) => Some(uart.data.iter().map(|byte| (uart.t, *byte))),
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// Event list of `name` on `chip` up to `end`.
    fn event_list(chip: &str, name: &str, pins: &[(&str, &str)], end: u64) -> Vec<Message> {
        let (child, mut client) = serve(chip, &firmware(chip, name));
        client.pinmap_modes(chip, pins);
        let events = run_to(&mut client, end, &|_| 1.0);
        close(client, child);
        events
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

    /// Every message but `stopped` of `advance` steps until `t_acc` is
    /// `end`.
    fn run_until(client: &mut Client, end: u64) -> Vec<Message> {
        let mut events = Vec::new();
        while client.accepted_time() < end {
            let step = client.advance(end).unwrap();
            events.extend(
                step.into_iter()
                    .filter(|message| !matches!(message, Message::Stopped { .. })),
            );
        }
        events
    }

    fn power_trace(chip: &str) {
        // emu#028 C4: run -> sleep (WFI, SysTick after 1 ms) -> run ->
        // run 8 MHz (HPRE /2) -> stop (SLEEPDEEP).
        let _slot = renode_slot();
        let (child, mut client) = serve_with(chip, &firmware(chip, "power"), &["power", "uart"]);
        client.pinmap_modes(chip, &[("PA5", "out")]);
        let events = run_until(&mut client, 5 * MS);
        close(client, child);
        let trace = common::power_lines(&events);
        let expected = match chip {
            "stm32f4" => include_str!("traces/stm32f4_power.power"),
            _ => include_str!("traces/stm32g0_power.power"),
        };
        common::check_power_trace(&trace, expected)
            .unwrap_or_else(|error| panic!("{chip}: {error}\n{}", trace.join("\n")));
        // C7: the trace check sees one swapped state.
        let swapped = expected.replacen(" cpu sleep", " cpu stop", 1);
        assert!(common::check_power_trace(&trace, &swapped).is_err());
    }

    #[test]
    fn power_states_of_wfi_stop_and_clock_f4() {
        power_trace("stm32f4");
    }

    #[test]
    fn power_states_of_wfi_stop_and_clock_g0() {
        power_trace("stm32g0");
    }

    #[test]
    fn busy_loop_reports_no_sleep() {
        // emu#028 C9: uart_echo polls the USART, never WFI.
        let _slot = renode_slot();
        for chip in CHIPS {
            let (child, mut client) =
                serve_with(chip, &firmware(chip, "uart_echo"), &["power", "uart"]);
            client.pinmap_modes(chip, &[("PA2", "out"), ("PA3", "in")]);
            let events = run_until(&mut client, 5 * MS);
            close(client, child);
            assert_eq!(
                common::power_lines(&events),
                ["0 cpu run 16000000"],
                "{chip}: {events:?}"
            );
        }
    }

    #[test]
    fn serve_starts_and_stops_renode() {
        let _renode = renode_slot();
        // C1, C11
        let output = Command::new(env!("CARGO_BIN_EXE_lohuwika-emu"))
            .current_dir(root())
            .arg("list-targets")
            .output()
            .unwrap();
        let list = String::from_utf8(output.stdout).unwrap();
        for chip in CHIPS {
            let name = chip.to_uppercase();
            assert!(
                list.contains(&format!(
                    "{chip}        {name}                   Renode     available\n"
                )),
                "{list}"
            );
            let (child, client) = serve(chip, &firmware(chip, "blink"));
            let renode = children(child.id());
            assert_eq!(renode.len(), 1, "one Renode child");
            let pid = renode[0];
            assert_eq!(close(client, child), "");
            assert!(
                !Path::new(&format!("/proc/{pid}")).exists(),
                "Renode still runs after bye"
            );
        }
    }

    fn blink(chip: &str) {
        let (child, client) = serve(chip, &firmware(chip, "blink"));
        check_blink(chip, child, client);
    }

    /// Blink edges of the session `child`, `client`.
    fn check_blink(chip: &str, child: Child, mut client: Client) {
        // C3: TIM2 CH1 toggles PA5 every 500000 ticks; the counter starts
        // about 750 ns after reset, the first match is at CNT = 499999.
        client.pinmap_modes(chip, &[("PA5", "out")]);
        let events = edges(&run_to(&mut client, 1_600 * MS, &|_| 0.0), "PA5");
        close(client, child);
        let levels: Vec<u8> = events.iter().map(|e| e.1).collect();
        assert_eq!(levels, [1, 0, 1], "{chip}: {events:?}");
        for (n, (t, _)) in events.iter().enumerate() {
            let expected = 500 * MS * (n as u64 + 1);
            assert!(
                t.abs_diff(expected) <= TICK,
                "{chip}: edge {n} at {t} ps, expected {expected} +- {TICK}"
            );
        }
        // Period exact to the ps: the timer counts ARR + 1 ticks.
        assert_eq!(events[1].0 - events[0].0, 500 * MS, "{chip}");
        assert_eq!(events[2].0 - events[1].0, 500 * MS, "{chip}");
    }

    #[test]
    fn blink_toggles_pa5_every_half_second_f4() {
        let _renode = renode_slot();
        blink("stm32f4");
    }

    #[test]
    fn blink_toggles_pa5_every_half_second_g0() {
        let _renode = renode_slot();
        blink("stm32g0");
    }

    /// Copies `from` (files only) into the new folder `to`.
    fn copy_dir(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
            }
        }
    }

    /// `serve --target stm32f4` with blink in `cwd` by `program`, with
    /// `LOHUWIKA_EMU_RENODE_SCRIPTS` = `scripts` or unset.
    fn spawn_blink(program: &Path, cwd: &Path, scripts: Option<&Path>) -> Child {
        let firmware = root()
            .join(firmware("stm32f4", "blink"))
            .canonicalize()
            .unwrap();
        scripts_command(program, cwd, scripts)
            .arg("serve")
            .args(["--target", "stm32f4", "--encoding", "json", "--firmware"])
            .arg(firmware)
            .spawn()
            .unwrap()
    }

    #[test]
    fn platform_files_next_to_the_program_or_from_the_env_folder() {
        // emu#081 R5, C1, C2, C9, C10: program and a copy of `renode/` in a
        // temp folder outside the repository; the working directory is
        // another temp folder that has only `downloads` (Renode itself is
        // still found there).
        let _renode = renode_slot();
        let base = temp_dir("stm32-next-to-program").canonicalize().unwrap();
        let install = base.join("install");
        let cwd = base.join("cwd");
        std::fs::create_dir_all(&install).unwrap();
        std::fs::create_dir_all(&cwd).unwrap();
        let program = program_copy(&install);
        copy_dir(&root().join("renode"), &install.join("renode"));
        std::os::unix::fs::symlink(
            root().join("downloads").canonicalize().unwrap(),
            cwd.join("downloads"),
        )
        .unwrap();

        // C2, C9: `renode/` next to the program.
        let (child, client) = handshake(spawn_blink(&program, &cwd, None), &["sample", "uart"]);
        check_blink("stm32f4", child, client);

        // C1: env folder, the program of the build without `renode/` next
        // to it.
        let scripts = base.join("scripts");
        std::fs::rename(install.join("renode"), &scripts).unwrap();
        let build = Path::new(env!("CARGO_BIN_EXE_lohuwika-emu"));
        let (child, client) = handshake(
            spawn_blink(build, &cwd, Some(&scripts)),
            &["sample", "uart"],
        );
        check_blink("stm32f4", child, client);

        // C10: `renode/` removed from the temp folder: the lookup fails.
        let result = finish(spawn_blink(&program, &cwd, None));
        std::fs::remove_dir_all(&base).unwrap();
        assert_eq!(
            result,
            (
                Some(1),
                String::new(),
                format!(
                    "error EMU091: renode platform files not found; searched: {}, {}\n",
                    install.join("renode").display(),
                    cwd.join("renode").display()
                )
            )
        );
    }

    #[test]
    fn quiet_horizon_then_backward_advance_is_rejected() {
        let _renode = renode_slot();
        // C4: no edge before 100 ms; `stopped` exactly at the horizon.
        for chip in CHIPS {
            let (child, mut client) = serve(chip, &firmware(chip, "blink"));
            client.pinmap_modes(chip, &[("PA5", "out")]);
            let step = client.advance(100 * MS).unwrap();
            assert_eq!(
                step,
                [Message::Stopped {
                    at: 100 * MS,
                    reason: StopReason::Horizon
                }],
                "{chip}"
            );
            client.send(&Message::Advance { until: 50 * MS });
            let (code, text) = client.expect_error(STEP);
            assert_eq!(code, "P0010");
            assert_eq!(
                text,
                "invalid value for 'until' in 'advance': must be greater than 100000000000"
            );
            let (code, _, _) = finish(child);
            assert_eq!(code, Some(1));
        }
    }

    #[test]
    fn advance_to_the_current_time_is_p0010() {
        let _renode = renode_slot();
        // DRAFT.md section 7 (`until` > t_acc), decision 2026-12-09-006
        // point 3: `P0010` on every target.
        let (child, mut client) = serve("stm32g0", &firmware("stm32g0", "blink"));
        client.pinmap_modes("stm32g0", &[("PA5", "out")]);
        client.advance(10 * MS).unwrap();
        client.send(&Message::Advance { until: 10 * MS });
        let (code, text) = client.expect_error(STEP);
        assert_eq!(code, "P0010");
        assert_eq!(
            text,
            "invalid value for 'until' in 'advance': must be greater than 10000000000"
        );
        let (code, _, _) = finish(child);
        assert_eq!(code, Some(1));
    }

    fn pwm(chip: &str) {
        // C5: 1 kHz, 25 % duty, three periods.
        let (child, mut client) = serve(chip, &firmware(chip, "pwm"));
        client.pinmap_modes(chip, &[("PA6", "out")]);
        let events = edges(&run_to(&mut client, 3_500 * US, &|_| 0.0), "PA6");
        close(client, child);
        let period = 1_000 * US;
        let high = 250 * US;
        let rises: Vec<u64> = events.iter().filter(|e| e.1 == 1).map(|e| e.0).collect();
        let falls: Vec<u64> = events.iter().filter(|e| e.1 == 0).map(|e| e.0).collect();
        assert!(rises.len() >= 4 && falls.len() >= 3, "{chip}: {events:?}");
        for pair in rises.windows(2) {
            assert!(
                (pair[1] - pair[0]).abs_diff(period) <= TICK,
                "{chip}: frequency: period {} ps, expected {period} ps (1000 Hz)",
                pair[1] - pair[0]
            );
        }
        for (rise, fall) in rises.iter().zip(&falls) {
            assert!(
                (fall - rise).abs_diff(high) <= TICK,
                "{chip}: duty: high time {} ps, expected {high} ps (25 %)",
                fall - rise
            );
        }
    }

    #[test]
    fn pwm_has_period_and_high_time_of_the_timer_f4() {
        let _renode = renode_slot();
        pwm("stm32f4");
    }

    #[test]
    fn pwm_has_period_and_high_time_of_the_timer_g0() {
        let _renode = renode_slot();
        pwm("stm32g0");
    }

    /// Text lines the `adc` example sends for the given voltages.
    fn adc_lines(chip: &str, voltages: &[f64]) -> Vec<String> {
        let (child, mut client) = serve(chip, &firmware(chip, "adc"));
        client.pinmap_modes(chip, &[("PA0", "adc"), ("PA2", "out")]);
        let count = std::cell::Cell::new(0);
        let volts = |pin: &str| {
            assert_eq!(pin, "PA0");
            let n = count.get();
            count.set(n + 1);
            voltages[n.min(voltages.len() - 1)]
        };
        // One conversion every 10 ms; the line takes 5 frames.
        // `put_number` waits for TXE: about 4.2 ms per line before the next
        // 10 ms delay starts.
        let end = 16 * MS * voltages.len() as u64;
        let events = run_to(&mut client, end, &volts);
        close(client, child);
        let text: Vec<u8> = uart_bytes(&events).iter().map(|(_, b)| *b).collect();
        String::from_utf8(text)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn adc_converts_engine_voltages() {
        let _renode = renode_slot();
        // C7, C8 (first part)
        for chip in CHIPS {
            let lines = adc_lines(chip, &[1.65, 0.0, 3.3, 3.6]);
            assert!(lines.len() >= 4, "{chip}: {lines:?}");
            let mid: i32 = lines[0].parse().unwrap();
            assert!((2047..=2049).contains(&mid), "{chip}: 1.65 V gave {mid}");
            assert_eq!(&lines[1..4], ["0", "4095", "4095"], "{chip}");
        }
    }

    #[test]
    fn adc_channel_without_node_stops_with_emu012() {
        let _renode = renode_slot();
        // C8 (second part): PA0 (channel 0) is not mapped as `adc`.
        for chip in CHIPS {
            let (child, mut client) = serve(chip, &firmware(chip, "adc"));
            client.pinmap_modes(chip, &[("PA1", "adc"), ("PA2", "out")]);
            client.send(&Message::Advance { until: 100 * MS });
            // TC-010-1: the reason comes as `bye` `P0014` (emu#010).
            assert_eq!(
                client.expect_endpoint_error(),
                "EMU012: ADC channel 0 has no mapped node",
                "{chip}"
            );
            let (code, stdout, stderr) = finish(child);
            assert_eq!(code, Some(1));
            assert!(stdout.is_empty());
            assert_eq!(stderr, "error EMU012: ADC channel 0 has no mapped node\n");
        }
    }

    /// Runs `uart_echo` on `chip` with engine bytes `(t, byte)` on PA3 up to
    /// `end`. Inputs discarded by an early stop are sent again (DRAFT.md
    /// section 7).
    fn echo(chip: &str, inputs: &[(u64, u8)], end: u64) -> (Vec<(u64, u8)>, Vec<Message>, String) {
        let (child, mut client) = serve(chip, &firmware(chip, "uart_echo"));
        client.pinmap_modes(chip, &[("PA3", "in"), ("PA2", "out")]);
        let mut t_acc = 0;
        let mut events = Vec::new();
        while t_acc < end {
            for (t, byte) in inputs.iter().filter(|(t, _)| *t >= t_acc && *t > 0) {
                client.send(&Message::Uart(Uart {
                    t: *t,
                    pin: "PA3".to_string(),
                    baud: 9598,
                    format: "8N1".to_string(),
                    data: vec![*byte],
                }));
            }
            let step = match client.advance(end) {
                Ok(step) => step,
                Err(error) => {
                    let (_, _, stderr) = finish(child);
                    panic!("{chip}: {error}; stderr: {stderr}");
                }
            };
            for message in step {
                match message {
                    Message::Stopped { at, reason } => {
                        t_acc = if reason == StopReason::Event {
                            at + 1
                        } else {
                            at
                        };
                    }
                    other => events.push(other),
                }
            }
        }
        let stderr = close(client, child);
        (uart_bytes(&events), events, stderr)
    }

    #[test]
    fn uart_echo_returns_bytes_in_order() {
        let _renode = renode_slot();
        // C9: A, B, C one frame apart, after RX is on (1 ms).
        let start = 2 * MS;
        let frame = 10 * BIT;
        let inputs = [
            (start, b'A'),
            (start + frame, b'B'),
            (start + 2 * frame, b'C'),
        ];
        for chip in CHIPS {
            let (bytes, events, stderr) = echo(chip, &inputs, 10 * MS);
            assert_eq!(stderr, "", "{chip}");
            assert_eq!(
                bytes.iter().map(|(_, b)| *b).collect::<Vec<_>>(),
                b"ABC",
                "{chip}: {events:?}"
            );
            // Received after the stop bit, sent within a few cycles.
            for ((t, _), (sent, _)) in bytes.iter().zip(&inputs) {
                let received = sent + frame;
                assert!(
                    *t > received && *t < received + 2 * US,
                    "{chip}: echo at {t} ps, received at {received}"
                );
            }
            for message in &events {
                if let Message::Uart(uart) = message {
                    // Bit time 104187500 ps: baud 1e12 / 104187500 = 9598.
                    assert_eq!((uart.baud, uart.format.as_str()), (9598, "8N1"), "{chip}");
                }
            }
        }
    }

    #[test]
    fn uart_line_time_spaces_back_to_back_bytes() {
        let _renode = renode_slot();
        // The adc example writes "2048\n" as fast as TXE allows: start bits
        // one frame (10 bits) apart.
        for chip in CHIPS {
            let (child, mut client) = serve(chip, &firmware(chip, "adc"));
            client.pinmap_modes(chip, &[("PA0", "adc"), ("PA2", "out")]);
            let events = run_to(&mut client, 16 * MS, &|_| 1.65);
            close(client, child);
            let bytes = uart_bytes(&events);
            assert_eq!(bytes.len(), 5, "{chip}: {bytes:?}");
            for pair in bytes.windows(2) {
                assert_eq!(pair[1].0 - pair[0].0, 10 * BIT, "{chip}: {bytes:?}");
            }
        }
    }

    #[test]
    fn uart_byte_before_receiver_on_is_dropped_with_emu022() {
        let _renode = renode_slot();
        // C10: the receiver goes on 1 ms after reset.
        for chip in CHIPS {
            let (bytes, _, stderr) = echo(chip, &[(500 * US, b'A')], 5 * MS);
            assert!(bytes.is_empty(), "{chip}: {bytes:?}");
            assert_eq!(
                stderr, "warning EMU022: UART RX byte 0x41 dropped, receiver disabled\n",
                "{chip}"
            );
        }
    }

    #[test]
    fn firmware_for_the_other_chip_is_emu019() {
        let _renode = renode_slot();
        // C12 (second part)
        for (chip, other) in [("stm32f4", "stm32g0"), ("stm32g0", "stm32f4")] {
            let path = firmware(other, "blink");
            let child = spawn_in(&root(), &["serve", "--target", chip, "--firmware", &path]);
            let (code, stdout, stderr) = finish(child);
            assert_eq!((code, stdout.as_str()), (Some(1), ""), "{chip}");
            assert_eq!(
                stderr,
                format!("error EMU019: firmware '{path}' is not for {chip}\n")
            );
        }
    }

    #[test]
    fn client_drop_ends_a_long_run() {
        let _renode = renode_slot();
        // emu#006 C2 for Renode: the client goes away during a long
        // `advance`; Renode is stopped, serve ends.
        let (child, mut client) = serve("stm32f4", &firmware("stm32f4", "blink"));
        client.pinmap_modes("stm32f4", &[("PB0", "out")]);
        let renode = children(child.id());
        client.send(&Message::Advance {
            until: 1_000_000 * MS,
        });
        std::thread::sleep(Duration::from_millis(500));
        drop(client);
        let start = Instant::now();
        let (code, _, stderr) = finish(child);
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "took {:?}",
            start.elapsed()
        );
        assert_eq!(code, Some(1), "{stderr}");
        assert!(stderr.contains("EMU027"), "{stderr}");
        assert!(!Path::new(&format!("/proc/{}", renode[0])).exists());
    }

    #[test]
    fn unmodelled_register_write_is_logged_once_with_emu017() {
        let _renode = renode_slot();
        // rd.md edge case: one log line per register, no stop. Fixture
        // built now with the fetched toolchain: two writes to TIM2 DMAR
        // (own model, not modelled) and one to PWR (Renode model, tag only).
        let dir = temp_dir("stm32-unmodelled");
        let source = dir.join("unmodelled.c");
        std::fs::write(
            &source,
            "#include \"regs.h\"\n\
             int main(void)\n{\n\
             \tclocks_on();\n\
             \tREG(TIM2_BASE + 0x48u) = 1;\n\
             \tREG(TIM2_BASE + 0x48u) = 2;\n\
             \tREG(0x40007000u) = 1;\n\
             \tfor (;;)\n\t\t__asm__ volatile(\"wfi\");\n}\n",
        )
        .unwrap();
        let elf = dir.join("unmodelled.elf");
        let built = Command::new(root().join("downloads/arm-none-eabi/bin/arm-none-eabi-gcc"))
            .args([
                "-mcpu=cortex-m4",
                "-mthumb",
                "-DSTM32F4",
                "-Os",
                "-ffreestanding",
            ])
            .args(["-nostdlib", "-Wl,--no-warn-rwx-segments", "-o"])
            .arg(&elf)
            .arg("-I")
            .arg(root().join("examples/stm32"))
            .arg("-T")
            .arg(root().join("examples/stm32/f4.ld"))
            .arg(root().join("examples/stm32/startup.c"))
            .arg(&source)
            .arg("-lgcc")
            .status();
        assert!(built.unwrap().success(), "fixture does not build");
        let (child, mut client) = serve("stm32f4", elf.to_str().unwrap());
        client.pinmap_modes("stm32f4", &[("PA5", "out")]);
        let events = run_to(&mut client, MS, &|_| 0.0);
        let stderr = close(client, child);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(events.is_empty(), "{events:?}");
        assert_eq!(
            stderr,
            "warning EMU017: write to unmodelled register tim2+0x48 ignored\n\
             warning EMU017: write to unmodelled register pwr+0x0 ignored\n"
        );
    }

    fn twice(chip: &str) {
        // C19
        for (name, pins, end) in [
            ("blink", &[("PA5", "out")][..], 1_100 * MS),
            ("pwm", &[("PA6", "out")][..], 5 * MS),
            ("adc", &[("PA0", "adc"), ("PA2", "out")][..], 25 * MS),
        ] {
            let first = event_list(chip, name, pins, end);
            assert!(!first.is_empty(), "{chip} {name}");
            assert_eq!(first, event_list(chip, name, pins, end), "{chip} {name}");
        }
        let inputs = [(2 * MS, b'A'), (3 * MS, b'B')];
        let first = echo(chip, &inputs, 6 * MS).1;
        assert_eq!(first, echo(chip, &inputs, 6 * MS).1, "{chip} uart_echo");
    }

    #[test]
    fn two_runs_give_identical_event_lists_f4() {
        let _renode = renode_slot();
        twice("stm32f4");
    }

    #[test]
    fn two_runs_give_identical_event_lists_g0() {
        let _renode = renode_slot();
        twice("stm32g0");
    }
}

/// emu#028: `*` times in an expected power trace (no emulator needed).
mod trace_check {
    use super::common::check_power_trace;

    fn lines(text: &str) -> Vec<String> {
        text.lines().map(str::to_string).collect()
    }

    #[test]
    fn star_time_matches_any_time_but_not_another_state() {
        let trace = lines("0 cpu run 16000000\n40915732000 cpu idle");
        assert_eq!(
            check_power_trace(&trace, "0 cpu run 16000000\n* cpu idle"),
            Ok(())
        );
        assert_eq!(
            check_power_trace(&trace, "0 cpu run 16000000\n* cpu active"),
            Err("power message 1: got '40915732000 cpu idle', expected '* cpu active'".to_string())
        );
        // A fixed time still has to match exactly.
        assert_eq!(
            check_power_trace(&trace, "0 cpu run 16000000\n40915752000 cpu idle"),
            Err(
                "power message 1: got '40915732000 cpu idle', expected '40915752000 cpu idle'"
                    .to_string()
            )
        );
    }

    #[test]
    fn time_going_down_is_rejected() {
        let trace = lines("5000 cpu run 16000000\n4000 cpu idle");
        assert_eq!(
            check_power_trace(&trace, "* cpu run 16000000\n* cpu idle"),
            Err("power message 1: time of '4000 cpu idle' not a number or before 5000".to_string())
        );
    }
}
