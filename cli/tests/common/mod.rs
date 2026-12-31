// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Helpers for the tests that run `lohuwika-emu serve` as a process
//! (`serve.rs`, `avr.rs`). Needs `mod client;` in the including test.

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::panic)]
// Each including test binary uses a subset (avr.rs on Windows: no `read_listening`).
#![allow(dead_code)]

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::client::STEP;

/// Starts `lohuwika-emu` with `args` in `dir`, stdout and stderr piped.
pub fn spawn_in(dir: &Path, args: &[&str]) -> Child {
    Command::new(env!("CARGO_BIN_EXE_lohuwika-emu"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap()
}

/// Reads the first stdout line; the address of `listening on <address>`,
/// or the whole line if it has another form.
pub fn read_listening(child: &mut Child) -> Result<String, String> {
    let mut line = String::new();
    BufReader::new(child.stdout.as_mut().unwrap())
        .read_line(&mut line)
        .unwrap();
    match line.strip_prefix("listening on ") {
        Some(address) => Ok(address.trim_end().to_string()),
        None => Err(line),
    }
}

/// Waits at most 10 s for the exit; returns exit code, rest of stdout,
/// stderr.
pub fn finish(mut child: Child) -> (Option<i32>, String, String) {
    let end = Instant::now() + STEP;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() > end {
            child.kill().unwrap();
            panic!("serve did not exit within 10 s");
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut stdout)
        .unwrap();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    (status.code(), stdout, stderr)
}

/// `power` messages of `messages` as trace lines (emu#028):
/// `<t> <domain> <state> [<clock_hz>] [detail=<text>]`.
pub fn power_lines(messages: &[lohuwika_emu_bridge::protocol::Message]) -> Vec<String> {
    use lohuwika_emu_bridge::protocol::{Message, Power};
    messages
        .iter()
        .filter_map(|message| match message {
            Message::Power(Power {
                t,
                domain,
                state,
                clock_hz,
                detail,
            }) => {
                let mut line = format!("{t} {domain} {state}");
                if let Some(clock) = clock_hz {
                    line.push_str(&format!(" {clock}"));
                }
                if let Some(detail) = detail {
                    line.push_str(&format!(" detail={detail}"));
                }
                Some(line)
            }
            _ => None,
        })
        .collect()
}

/// Compares trace lines with an expected trace (`#` lines and blank lines
/// ignored). An expected time `*` matches any time: the rest of the line
/// must match, and the times of all lines must not go down. `Err`: the
/// first difference.
pub fn check_power_trace(actual: &[String], expected: &str) -> Result<(), String> {
    let expected: Vec<&str> = expected
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let mut last_t = 0u64;
    for (index, wanted) in expected.iter().enumerate() {
        let same = |line: &str| match wanted.strip_prefix("* ") {
            Some(rest) => line.split_once(' ').map(|(_, tail)| tail) == Some(rest),
            None => line == *wanted,
        };
        if let Some(line) = actual.get(index) {
            let t = line.split(' ').next().and_then(|t| t.parse::<u64>().ok());
            match t {
                Some(t) if t >= last_t => last_t = t,
                _ => {
                    return Err(format!(
                        "power message {index}: time of '{line}' not a number or before {last_t}"
                    ));
                }
            }
        }
        match actual.get(index) {
            Some(line) if same(line) => {}
            Some(line) => {
                return Err(format!(
                    "power message {index}: got '{line}', expected '{wanted}'"
                ));
            }
            None => return Err(format!("power message {index} missing: '{wanted}'")),
        }
    }
    if actual.len() > expected.len() {
        return Err(format!(
            "unexpected power message {}: '{}'",
            expected.len(),
            actual[expected.len()]
        ));
    }
    Ok(())
}

/// Copies the program `from` to `to`, so that it can be started at once.
///
/// emu#103: on Linux `cp` writes the copy, not this process. A write
/// descriptor of this process is inherited by every child that another test
/// thread forks, until that child calls `exec`. Starting the copy in that
/// window fails with `ETXTBSY` ("Text file busy"). Writing to another name and
/// renaming does not help: the open descriptor belongs to the same file.
pub fn copy_program(from: &Path, to: &Path) {
    #[cfg(target_os = "linux")]
    {
        let status = Command::new("cp").arg(from).arg(to).status().unwrap();
        assert!(
            status.success(),
            "cp {} {}: {status}",
            from.display(),
            to.display()
        );
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::fs::copy(from, to).unwrap();
    }
}

/// Copy of the program in `folder`, under its own name.
pub fn program_copy(folder: &Path) -> PathBuf {
    let exe = Path::new(env!("CARGO_BIN_EXE_lohuwika-emu"));
    let copy = folder.join(exe.file_name().unwrap());
    copy_program(exe, &copy);
    copy
}

/// emu#103, emu#104: makes 50 program copies with `copy` (argument: an empty
/// folder for the copy; result: the copied program) while 4 threads start
/// programs, and starts each copy with `--version` at once. Panics with every
/// start that failed, for example with `Text file busy`.
#[cfg(target_os = "linux")]
pub fn copies_start_while_other_threads_spawn(dir: &Path, copy: &dyn Fn(&Path) -> PathBuf) {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    let _ = std::fs::remove_dir_all(dir);
    let stop = Arc::new(AtomicBool::new(false));
    let spawners: Vec<_> = (0..4)
        .map(|_| {
            let stop = Arc::clone(&stop);
            std::thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    Command::new(env!("CARGO_BIN_EXE_lohuwika-emu"))
                        .arg("--version")
                        .output()
                        .unwrap();
                }
            })
        })
        .collect();
    let mut failures = Vec::new();
    for i in 0..50 {
        let folder = dir.join(i.to_string());
        std::fs::create_dir_all(&folder).unwrap();
        let exe = copy(&folder);
        match Command::new(&exe).arg("--version").output() {
            Ok(output) if output.status.success() => {}
            other => failures.push(format!("copy {i}: {other:?}")),
        }
    }
    stop.store(true, Ordering::Relaxed);
    for spawner in spawners {
        spawner.join().unwrap();
    }
    std::fs::remove_dir_all(dir).unwrap();
    assert!(failures.is_empty(), "{failures:#?}");
}
