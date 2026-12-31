// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Hook ABI (emu#006 R4): the bridge core of the QEMU patches
//! (`qemu/hooks/lohuwika_emu_core.c`) with a plain C test host
//! (`tests/abi/host.c`) instead of QEMU, built here with the system C
//! compiler `cc`. A device model with another ABI number than
//! `LOHUWIKA_EMU_ABI` (1) is refused with `EMU016`.

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::panic)]
// The QEMU side builds only on Linux (scripts/build-qemu.sh); a C compiler
// named `cc` exists on Linux and macOS.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Builds the test host with a device model of ABI number `abi`.
fn host(abi: i32) -> PathBuf {
    host_with(abi, "plain", &[])
}

/// Like [`host`], with extra `-D` defines; `name` keeps the builds apart.
fn host_with(abi: i32, name: &str, defines: &[&str]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "lohuwika-emu-abi-{}-{abi}-{name}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join(format!("host-{abi}"));
    let repo = repo();
    let status = Command::new("cc")
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-O1"])
        .arg(format!("-DFIXTURE_ABI={abi}"))
        .args(defines.iter().map(|define| format!("-D{define}")))
        .arg("-I")
        .arg(repo.join("bridge/include"))
        .arg("-I")
        .arg(repo.join("qemu/hooks"))
        .arg(repo.join("qemu/hooks/lohuwika_emu_core.c"))
        .arg(repo.join("bridge/tests/abi/host.c"))
        .arg("-o")
        .arg(&out)
        .status()
        .unwrap();
    assert!(status.success(), "cc failed for ABI {abi}");
    out
}

/// Runs the host with `input` lines; returns its stdout lines and exit code.
fn run(host: &Path, input: &str) -> (Vec<String>, Option<i32>) {
    let mut child = Command::new(host)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // A host that rejects the model exits at once, maybe before it reads
    // stdin: a broken pipe here is not a failure, the output decides.
    match child.stdin.take().unwrap().write_all(input.as_bytes()) {
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => {}
        other => other.unwrap(),
    }
    let lines = BufReader::new(child.stdout.take().unwrap())
        .lines()
        .map(Result::unwrap)
        .collect();
    let code = child.wait().unwrap().code();
    std::fs::remove_dir_all(host.parent().unwrap()).unwrap();
    (lines, code)
}

#[test]
fn model_of_the_bridge_abi_reports_edges() {
    let (lines, code) = run(&host(1), "run 2500\nrun 2500\nrun 2500\nquit\n");
    assert_eq!(
        lines,
        [
            "ready",
            "edge 1000 2 1",
            "stopped 1000 event",
            "edge 2000 2 0",
            "stopped 2000 event",
            "stopped 2500 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn model_of_another_abi_is_emu016() {
    for abi in [0, 2] {
        let (lines, code) = run(&host(abi), "run 2500\nquit\n");
        assert_eq!(
            lines,
            [format!(
                "error EMU016 ABI version mismatch: device model {abi}, bridge 1"
            )],
            "ABI {abi}"
        );
        assert_eq!(code, Some(1), "ABI {abi}");
    }
}

/// emu#023: `input` lines reach the model's input handler at their time,
/// after the start at time 0; `discard` drops the later ones.
#[test]
fn inputs_reach_the_model_at_their_time() {
    let host = host_with(1, "input", &["FIXTURE_INPUT"]);
    let (lines, code) = run(
        &host,
        "input 0 EN 0\ninput 1500 EN 1\ninput 700 46 1\ninput 1500 0 0\n\
         input 2200 3 1\ndiscard 2000\nrun 2500\nrun 2500\nrun 2500\nquit\n",
    );
    assert_eq!(
        lines,
        [
            "ready",
            "in 0 EN 0",
            "in 0 START 1",
            "in 700 46 1",
            "edge 1000 2 1",
            "stopped 1000 event",
            "in 1500 EN 1",
            "in 1500 0 0",
            "edge 2000 2 0",
            "stopped 2000 event",
            "stopped 2500 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn bad_input_line_is_emu015() {
    for line in [
        "input 10 X 1",
        "input 10 3 2",
        "input 10 1024 1",
        "input 10 EN",
    ] {
        let host = host_with(1, "bad", &["FIXTURE_INPUT"]);
        let (lines, code) = run(&host, &format!("{line}\nrun 2500\n"));
        assert_eq!(
            lines,
            [
                "ready".to_string(),
                format!("error EMU015 unknown command '{line}'")
            ],
            "{line}"
        );
        assert_eq!(code, Some(1), "{line}");
    }
}

#[test]
fn inputs_without_a_handler_start_nothing() {
    // A model without input handler (all models before emu#023): inputs
    // are accepted and dropped, no START.
    let host = host_with(1, "nohandler", &[]);
    let (lines, code) = run(&host, "input 500 EN 0\nrun 1500\nquit\n");
    assert_eq!(lines, ["ready", "edge 1000 2 1", "stopped 1000 event"]);
    assert_eq!(code, Some(0));
}

#[test]
fn wifi_messages_reach_the_model_at_their_time_and_go_back() {
    // emu#025: `wifi <ps> <hex>` both ways; pending like other inputs,
    // after pins at the same time; `discard` drops later ones.
    let host = host_with(1, "wifi", &["FIXTURE_WIFI", "FIXTURE_INPUT"]);
    let long = "ab".repeat(1600);
    let (lines, code) = run(
        &host,
        &format!(
            "wifi 1500 01ff\ninput 1500 EN 1\nwifi 700 {long}\nwifi 2300 0700\n\
             discard 2000\nrun 2500\nrun 2500\nrun 2500\nrun 2500\nrun 2500\nquit\n"
        ),
    );
    let back = format!("wifi 700 ac{}", "ab".repeat(1599));
    assert_eq!(
        lines,
        [
            "ready",
            "in 0 START 1",
            "wrx 700 1600 171",
            &back,
            "stopped 700 event",
            "edge 1000 2 1",
            "stopped 1000 event",
            "in 1500 EN 1",
            "wrx 1500 2 1",
            "wifi 1500 02ff",
            "stopped 1500 event",
            "edge 2000 2 0",
            "stopped 2000 event",
            "stopped 2500 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn bad_wifi_line_is_emu015() {
    // Negative: odd hex, not hex, empty, too long (1601 bytes).
    let long = "00".repeat(1601);
    for message in ["123", "zz", "", long.as_str()] {
        let host = host_with(1, "badwifi", &["FIXTURE_WIFI"]);
        let line = format!("wifi 10 {message}");
        let (lines, code) = run(&host, &format!("{line}\nrun 2500\n"));
        let shown: String = line.chars().take(60).collect();
        assert_eq!(
            lines,
            [
                "ready".to_string(),
                format!("error EMU015 unknown command '{shown}'")
            ],
            "{message}"
        );
        assert_eq!(code, Some(1), "{message}");
    }
}

/// emu#040: a routed UART names its TX pins after the byte, from the next
/// byte on; RX bytes by pin reach the UART that listens there at their
/// time, else `EMU013` once per pin. A UART without route keeps its number;
/// a UART routed to no pin (`D` at 3000 ps) gives no line.
#[test]
fn routed_uart_follows_its_pins() {
    let host = host_with(1, "uart", &["FIXTURE_UART"]);
    let (lines, code) = run(
        &host,
        "rx 1500 46 120\nrx 1600 5 1\nrx 1700 5 2\nrx 2500 46 121\nrx 2600 46 122\n\
         run 4000\nrun 4000\nrun 4000\nrun 4000\nquit\n",
    );
    assert_eq!(
        lines,
        [
            "ready",
            "uart 1000 1 10 8N1 65 3,46",
            "stopped 1000 event",
            "uart 1000 0 10 8N1 66",
            "stopped 1000 event",
            "rx 1500 1 120",
            "log EMU013 UART RX bytes on GPIO5 dropped, no UART listens on this pin",
            "uart 2000 1 10 8N1 67 4",
            "stopped 2000 event",
            "log EMU013 UART RX bytes on GPIO46 dropped, no UART listens on this pin",
            "stopped 4000 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn bad_rx_line_is_emu015() {
    for line in ["rx 10 1024 1", "rx 10 3 256", "rx 10 3"] {
        let host = host_with(1, "badrx", &["FIXTURE_UART"]);
        let (lines, code) = run(&host, &format!("{line}\nrun 2500\n"));
        assert_eq!(
            lines,
            [
                "ready".to_string(),
                format!("error EMU015 unknown command '{line}'")
            ],
            "{line}"
        );
        assert_eq!(code, Some(1), "{line}");
    }
}

/// emu#028: `lohuwika_emu_power` stops the run like an output, but only
/// after `power 1`; `power 0` switches it off again.
#[test]
fn power_states_after_power_on_only() {
    let host = host_with(1, "power", &["FIXTURE_POWER"]);
    let (lines, code) = run(
        &host,
        "run 1500\nrun 1500\npower 1\nrun 2500\nrun 2500\nrun 3500\nrun 3500\n\
         power 0\nrun 4500\nrun 4500\nquit\n",
    );
    assert_eq!(
        lines,
        [
            "ready",
            "edge 1000 2 1",
            "stopped 1000 event",
            "stopped 1500 horizon",
            "edge 2000 2 0",
            "stopped 2000 event",
            "power 2000 cpu idle 0 waiti",
            "stopped 2000 event",
            "edge 3000 2 1",
            "stopped 3000 event",
            "power 3000 cpu active 80000000",
            "stopped 3000 event",
            "edge 4000 2 0",
            "stopped 4000 event",
            "stopped 4500 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

/// emu#073: `lohuwika_emu_sleep` is reported and stops the run also
/// without `power 1`; with it, after the `power` line.
#[test]
fn sleep_changes_without_and_with_power_on() {
    let host = host_with(1, "sleep", &["FIXTURE_SLEEP"]);
    let (lines, code) = run(
        &host,
        "run 1500\nrun 1500\nrun 1500\npower 1\nrun 2500\nrun 2500\nrun 2500\nrun 2500\nquit\n",
    );
    assert_eq!(
        lines,
        [
            "ready",
            "edge 1000 2 1",
            "stopped 1000 event",
            "sleep 1000 active",
            "stopped 1000 event",
            "stopped 1500 horizon",
            "edge 2000 2 0",
            "stopped 2000 event",
            "power 2000 cpu light_sleep 0",
            "stopped 2000 event",
            "sleep 2000 light_sleep",
            "stopped 2000 event",
            "stopped 2500 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn bad_power_command_is_emu015() {
    for line in ["power 2", "power", "power x"] {
        let host = host_with(1, "badpower", &["FIXTURE_POWER"]);
        let (lines, code) = run(&host, &format!("{line}\nrun 2500\n"));
        assert_eq!(
            lines,
            [
                "ready".to_string(),
                format!("error EMU015 unknown command '{line}'")
            ],
            "{line}"
        );
        assert_eq!(code, Some(1), "{line}");
    }
}

#[test]
fn flash_erases_past_the_endurance_warn_once_per_sector() {
    // emu#050: endurance 3, one erase of sector 0 per 1000 ps: the 4th erase
    // (4000 ps) gives one EMU045 line, the 5th none. Other sectors erased
    // once stay quiet. Log lines do not stop the run.
    let host = host_with(1, "flash-warn", &["FIXTURE_FLASH"]);
    let (lines, code) = run(&host, "endurance 3 warn\nrun 5500\nquit\n");
    assert_eq!(
        lines,
        [
            "ready",
            "log EMU045 erase 4 of flash sector 0x000000 exceeds the endurance of 3 cycles",
            "stopped 5500 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn flash_erase_past_the_endurance_with_error_is_emu046() {
    let host = host_with(1, "flash-error", &["FIXTURE_FLASH"]);
    let (lines, code) = run(&host, "endurance 2 error\nrun 5500\nquit\n");
    assert_eq!(
        lines,
        [
            "ready",
            "error EMU046 erase 3 of flash sector 0x000000 exceeds the endurance of 2 cycles",
        ]
    );
    assert_eq!(code, Some(1));
}

#[test]
fn flash_erases_without_endurance_are_only_counted() {
    let host = host_with(1, "flash-none", &["FIXTURE_FLASH"]);
    let (lines, code) = run(&host, "run 5500\nquit\n");
    assert_eq!(lines, ["ready", "stopped 5500 horizon"]);
    assert_eq!(code, Some(0));
}

#[test]
fn bad_endurance_line_is_emu015() {
    // Negative: 0 cycles, unknown action, missing action.
    for line in ["endurance 0 warn", "endurance 3 stop", "endurance 3"] {
        let host = host_with(1, "flash-bad", &["FIXTURE_FLASH"]);
        let (lines, code) = run(&host, &format!("{line}\nrun 5500\nquit\n"));
        assert_eq!(
            lines,
            [
                "ready".to_string(),
                format!("error EMU015 unknown command '{line}'")
            ],
            "{line}"
        );
        assert_eq!(code, Some(1), "{line}");
    }
}

#[test]
fn bytes_that_wait_at_a_reset_still_go_out() {
    // emu#054: three bytes, the guest resets at 1000 ps. B and C leave at
    // their times, over a horizon; the input at 1500 ps reaches nobody.
    let host = host_with(1, "reset", &["FIXTURE_RESET=3", "FIXTURE_INPUT"]);
    let (lines, code) = run(
        &host,
        "run 2500\ninput 1500 EN 0\nrun 2500\nrun 2500\nrun 5000\nrun 5000\n",
    );
    assert_eq!(
        lines,
        [
            "ready",
            "in 0 START 1",
            "uart 1000 0 100 8N1 65",
            "stopped 1000 event",
            "uart 2000 0 100 8N1 66",
            "stopped 2000 event",
            "stopped 2500 horizon",
            "uart 3000 0 100 8N1 67",
            "stopped 3000 event",
            "reset",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn reset_without_waiting_bytes_ends_at_once() {
    // Negative (emu#054): no line, no stop, no wait for another run.
    let host = host_with(1, "reset-none", &["FIXTURE_RESET=0"]);
    let (lines, code) = run(&host, "run 2500\n");
    assert_eq!(lines, ["ready", "reset"]);
    assert_eq!(code, Some(0));
}

#[test]
fn quit_while_bytes_wait_at_a_reset_ends_the_emulator() {
    // Negative (emu#054): a session that ends meanwhile does not hang.
    let host = host_with(1, "reset-quit", &["FIXTURE_RESET=3"]);
    let (lines, code) = run(&host, "run 2500\nrun 1500\nquit\n");
    assert_eq!(
        lines,
        [
            "ready",
            "uart 1000 0 100 8N1 65",
            "stopped 1000 event",
            "stopped 1500 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn sample_waits_for_the_value_of_the_engine() {
    // emu#047: no time passes, the same run goes on after `value`.
    let host = host_with(1, "adc", &["FIXTURE_ADC"]);
    let (lines, code) = run(
        &host,
        "adc 4 36\nrun 2500\nvalue 1650000\nvalue -300000\nquit\n",
    );
    assert_eq!(
        lines,
        [
            "ready",
            "sample 1000 4",
            "adc 1000 1650000",
            "sample 2000 4",
            "adc 2000 -300000",
            "stopped 2500 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn model_sees_which_pins_are_adc_pins() {
    // emu#075. Negative: without an `adc` line, or an empty one, no pin.
    for (map, pins) in [("adc 4 36\n", "1000000010"), ("adc\n", "0"), ("", "0")] {
        // One build per run: `run` removes it.
        let host = host_with(1, "adcpins", &["FIXTURE_ADC_PINS"]);
        let (lines, code) = run(&host, &format!("{map}run 1500\nquit\n"));
        let want = format!("pins 1000 {pins}");
        assert_eq!(lines, ["ready", want.as_str(), "stopped 1500 horizon"]);
        assert_eq!(code, Some(0));
    }
}

#[test]
fn dac_on_and_off_stop_the_run_at_their_time() {
    // emu#074. Negative: off has no voltage (0), and nothing comes after it.
    let host = host_with(1, "dac", &["FIXTURE_DAC"]);
    let (lines, code) = run(&host, "run 5000\nrun 5000\nrun 5000\nquit\n");
    assert_eq!(
        lines,
        [
            "ready",
            "dac 1000 25 1 1650000",
            "stopped 1000 event",
            "dac 2000 25 0 0",
            "stopped 2000 event",
            "stopped 5000 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn touched_pads_follow_their_lines() {
    // emu#074: pending until its time, `discard` drops it, an `input` line
    // of the same pin is no touch.
    let host = host_with(1, "touch", &["FIXTURE_TOUCH"]);
    let (lines, code) = run(
        &host,
        "touch 1500 4 1\ntouch 2500 33 1\ntouch 2600 4 0\ntouch 3500 5 1\ndiscard 3000\n\
         input 0 7 1\nrun 4500\nquit\n",
    );
    assert_eq!(
        lines,
        [
            "ready",
            "touched 1000 0",
            "touched 2000 10",
            "touched 3000 200000000",
            "touched 4000 200000000",
            "stopped 4500 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn bad_touch_line_is_emu015() {
    for line in ["touch 0 64 1", "touch 0 4 2", "touch 0 EN 1", "touch 4 1"] {
        let host = host_with(1, "touchbad", &["FIXTURE_TOUCH"]);
        let (lines, code) = run(&host, &format!("{line}\nrun 2500\n"));
        assert_eq!(lines[1], format!("error EMU015 unknown command '{line}'"));
        assert_eq!(code, Some(1));
    }
}

#[test]
fn sample_without_node_or_value_is_an_error() {
    // Negative: no `adc` line, GPIO4 not in it, another line than `value`.
    let host = || host_with(1, "adcbad", &["FIXTURE_ADC"]);
    for map in ["", "adc\n", "adc 5 36\n"] {
        let (lines, code) = run(&host(), &format!("{map}run 2500\nvalue 1\n"));
        assert_eq!(
            lines,
            [
                "ready",
                "log EMU012 ADC2 channel 0 is GPIO4, not mapped with mode 'adc'",
                "error EMU012 ADC channel 0 has no mapped node",
            ],
            "{map:?}"
        );
        assert_eq!(code, Some(1));
    }
    for answer in ["value", "value 1x", "run 3000"] {
        let (lines, code) = run(&host(), &format!("adc 4\nrun 2500\n{answer}\n"));
        assert_eq!(
            lines[2],
            format!("error EMU015 expected 'value', got '{answer}'")
        );
        assert_eq!(code, Some(1));
    }
    for line in ["adc 64", "adc x", "adc4"] {
        let (lines, code) = run(&host(), &format!("{line}\nrun 2500\n"));
        assert_eq!(lines[1], format!("error EMU015 unknown command '{line}'"));
        assert_eq!(code, Some(1));
    }
}

#[test]
fn waiting_bytes_leave_the_fifo_at_the_line_rate() {
    // emu#052: three bytes at 1000 ps. `fifo <ps> <waiting> <busy>`: one byte
    // is on the line, the others wait; each start and the end of the last
    // frame tell the model.
    let host = host_with(1, "fifo", &["FIXTURE_FIFO=3"]);
    let (lines, code) = run(&host, "run 9000\nrun 9000\nrun 9000\nrun 9000\nquit\n");
    assert_eq!(
        lines,
        [
            "ready",
            "uart 1000 0 100 8N1 65",
            "stopped 1000 event",
            "fifo 1000 0 1",
            "fifo 1000 2 1",
            "uart 2000 0 100 8N1 65",
            "stopped 2000 event",
            "fifo 2000 1 1",
            "uart 3000 0 100 8N1 65",
            "stopped 3000 event",
            "fifo 3000 0 1",
            "fifo 4000 0 0",
            "stopped 9000 horizon",
        ]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn firmware_that_ignores_the_full_fifo_is_emu015() {
    // Negative (emu#052): 1024 bytes may wait, the next one ends the
    // session. One byte is on the line, so 1025 fit.
    for (bytes, last) in [
        ("FIXTURE_FIFO=1025", "fifo 1000 1024 1"),
        (
            "FIXTURE_FIFO=1026",
            "error EMU015 UART0: more than 1024 bytes wait for the line",
        ),
    ] {
        let host = host_with(1, "fifo-full", &[bytes]);
        let (lines, _) = run(&host, "run 9000\nrun 1500\nquit\n");
        assert_eq!(lines[3], "fifo 1000 0 1", "{bytes}");
        assert_eq!(lines[4], last, "{bytes}");
    }
}
