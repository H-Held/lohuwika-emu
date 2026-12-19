// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Protocol trace (emu#012) with the scripted target: `serve --trace`,
//! `replay`, `trace stats`. The AVR examples are in `avr/trace.rs`.

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "../../bridge/tests/client/mod.rs"]
mod client;

use std::path::{Path, PathBuf};

mod common;

use client::{Client, STEP};
use common::{finish, read_listening, spawn_in};
use lohuwika_emu_bridge::protocol::{Encoding, Message};
use lohuwika_emu_bridge::trace::{Dir, Trace};

type Output = (Option<i32>, String, String);

fn run(args: &[&str]) -> Output {
    finish(spawn_in(Path::new("."), args))
}

fn file(name: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("trace-{name}.jsonl"))
}

/// One `serve` of the scripted target with a trace; returns the trace text
/// and the output of `serve`.
fn record(
    name: &str,
    encoding: &str,
    extra: &[&str],
    session: &dyn Fn(&mut Client),
) -> (String, Output) {
    let path = file(name);
    let mut args = vec!["serve", "--target", "scripted", "--encoding", encoding];
    args.extend(["--trace", path.to_str().unwrap()]);
    args.extend(extra);
    let mut child = spawn_in(Path::new("."), &args);
    let spec = read_listening(&mut child).unwrap();
    let mut client = Client::connect(&spec, Encoding::parse(encoding).unwrap());
    session(&mut client);
    let output = finish(child);
    (std::fs::read_to_string(path).unwrap(), output)
}

fn demo(client: &mut Client) {
    client.hello();
    client.pinmap("scripted", &["LED", "TX"]);
    client.advance(1_200_000).unwrap();
    client.bye();
}

/// Writes `text` as a trace file and replays it.
fn replay(name: &str, text: &str, target: &str) -> Output {
    let path = file(name);
    std::fs::write(&path, text).unwrap();
    run(&["replay", path.to_str().unwrap(), "--target", target])
}

fn ok(stdout: &str) -> Output {
    (Some(0), stdout.to_string(), String::new())
}

fn failed(stderr: &str) -> Output {
    (Some(1), String::new(), stderr.to_string())
}

#[test]
fn trace_has_every_message_in_order_and_is_deterministic() {
    let (first, output) = record("order-a", "json", &[], &demo);
    assert_eq!(output, ok(""));
    let (second, _) = record("order-b", "json", &[], &demo);
    assert_eq!(first, second);
    let trace = Trace::parse(first.as_bytes()).unwrap();
    let messages: Vec<_> = trace
        .records
        .iter()
        .map(|r| (r.seq, r.dir, r.kind.as_str()))
        .collect();
    assert_eq!(
        messages,
        [
            (1, Dir::In, "hello"),
            (2, Dir::Out, "hello"),
            (3, Dir::In, "pinmap"),
            (4, Dir::In, "advance"),
            (5, Dir::Out, "edge"),
            (6, Dir::Out, "stopped"),
            (7, Dir::In, "bye"),
        ]
    );
    let lines: Vec<&str> = first.lines().collect();
    // `{"type":"advance","until":1200000}` and the line end: 35 bytes.
    assert_eq!(
        lines[3],
        r#"{"seq":4,"dir":"in","sim_t_ps":0,"bytes":35,"msg":{"type":"advance","until":1200000}}"#
    );
    // After `stopped` the accepted time is its `at`.
    assert_eq!(trace.records[6].sim_t_ps, trace.records[5].sim_t_ps);
    assert!(trace.records[6].sim_t_ps > 0);
    assert!(!first.contains("wall_ms") && !first.contains("truncated"));
}

#[test]
fn cbor_session_gives_the_same_messages_as_json() {
    let (json, _) = record("enc-json", "json", &[], &demo);
    let (cbor, output) = record("enc-cbor", "cbor", &[], &demo);
    assert_eq!(output, ok(""));
    let messages = |text: &str| -> Vec<_> {
        let trace = Trace::parse(text.as_bytes()).unwrap();
        trace.records.into_iter().map(|r| (r.dir, r.msg)).collect()
    };
    assert_eq!(messages(&json), messages(&cbor));
    assert_ne!(json, cbor, "wire bytes differ");
    assert_eq!(
        replay("enc-replay", &cbor, "scripted"),
        ok("replay ok: 7 messages\n")
    );
}

#[test]
fn trace_wall_adds_only_wall_ms() {
    let (plain, _) = record("wall-a", "json", &[], &demo);
    let (wall, output) = record("wall-b", "json", &["--trace-wall"], &|client| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        demo(client);
    });
    assert_eq!(output, ok(""));
    let mut times = Vec::new();
    let stripped: String = wall
        .lines()
        .map(|line| {
            let (head, tail) = line.split_once(",\"wall_ms\":").unwrap();
            let (ms, tail) = tail.split_once(',').unwrap();
            times.push(ms.parse::<u64>().unwrap());
            format!("{head},{tail}\n")
        })
        .collect();
    assert_eq!(stripped, plain);
    assert!(times[0] >= 20 && times.is_sorted(), "{times:?}");
}

#[test]
fn cut_messages_are_marked_and_cannot_be_replayed() {
    let (text, output) = record("cut", "json", &["--trace-max-msg-bytes", "64"], &demo);
    assert_eq!(output, ok(""));
    let trace = Trace::parse(text.as_bytes()).unwrap();
    let cut: Vec<_> = trace
        .records
        .iter()
        .filter(|r| r.msg.is_none())
        .map(|r| r.kind.as_str())
        .collect();
    // Types stay known; short messages stay whole.
    assert_eq!(cut, ["hello", "hello", "pinmap"]);
    assert_eq!(text.matches("\"truncated\":true").count(), 3);
    assert_eq!(
        replay("cut-replay", &text, "scripted"),
        failed(
            "error EMU032: trace line 1 has a cut message (--trace-max-msg-bytes) \
             and cannot be replayed\n"
        )
    );
}

#[test]
fn replay_names_the_first_difference() {
    let (text, _) = record("diff", "json", &[], &demo);
    assert_eq!(
        replay("diff-same", &text, "scripted"),
        ok("replay ok: 7 messages\n")
    );
    let changed = text.replace("\"level\":1", "\"level\":0");
    assert_ne!(changed, text);
    let (code, stdout, stderr) = replay("diff-level", &changed, "scripted");
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert!(
        stderr.starts_with("error EMU034: replay differs at seq 5: expected {\"type\":\"edge\"")
            && stderr.contains("\"level\":0}, got {")
            && stderr.ends_with("\"level\":1}\n"),
        "{stderr}"
    );
    // The trace has one answer more than the endpoint gives.
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let extra = lines[5].replace("\"seq\":6", "\"seq\":7");
    lines[6] = lines[6].replace("\"seq\":7", "\"seq\":8");
    lines.insert(6, extra);
    let (code, _, stderr) = replay("diff-more", &(lines.join("\n") + "\n"), "scripted");
    assert_eq!(code, Some(1));
    assert!(
        stderr.starts_with("error EMU034: replay differs at seq 7: expected {\"type\":\"stopped\"")
            && stderr.ends_with(", got no message\n"),
        "{stderr}"
    );
}

#[test]
fn replay_ignores_the_version_of_the_endpoint() {
    let (text, _) = record("version", "json", &[], &demo);
    let version = format!(
        "\"software\":{{\"name\":\"lohuwika-emu\",\"version\":\"{}\"}}",
        env!("CARGO_PKG_VERSION")
    );
    assert!(text.contains(&version), "{text}");
    let other = text.replace(
        &version,
        "\"software\":{\"name\":\"lohuwika-emu\",\"version\":\"99.0.0\"}",
    );
    assert_eq!(
        replay("version-other", &other, "scripted"),
        ok("replay ok: 7 messages\n")
    );
}

#[test]
fn session_with_protocol_error_replays() {
    let (text, (code, _, stderr)) = record("p0010", "json", &[], &|client| {
        client.hello();
        client.pinmap("scripted", &["LED"]);
        client.send(&Message::Advance { until: 0 });
        assert_eq!(client.expect_error(STEP).0, "P0010");
    });
    assert_eq!(code, Some(1));
    assert!(stderr.starts_with("error P0010: "), "{stderr}");
    assert!(text.lines().last().unwrap().contains("\"code\":\"P0010\""));
    assert_eq!(
        replay("p0010-replay", &text, "scripted"),
        ok("replay ok: 5 messages\n")
    );
}

#[test]
fn errors_of_the_connection_are_named_not_compared() {
    // A frame that is no JSON: not a message, so only the `bye` is recorded.
    let (text, _) = record("p0004", "json", &[], &|client| {
        client.hello();
        client.send_raw(b"x\n");
        assert_eq!(client.expect_error(STEP).0, "P0004");
    });
    assert_eq!(
        replay("p0004-replay", &text, "scripted"),
        ok("replay ok: 2 messages\n\
            note: seq 3 not compared: P0004 comes from the connection\n")
    );
    // Connection lost before the answer.
    let (text, _) = record("lost", "json", &[], &demo);
    let lost: String = text.lines().take(4).map(|l| format!("{l}\n")).collect();
    assert_eq!(
        replay("lost-replay", &lost, "scripted"),
        ok("replay ok: 4 messages\n\
            note: the trace ends before the last answer (connection lost)\n")
    );
}

#[test]
fn trace_of_a_session_without_engine_message() {
    let line = |code: &str, text: &str| {
        format!(
            "{{\"seq\":1,\"dir\":\"out\",\"sim_t_ps\":0,\"bytes\":90,\"msg\":{{\"type\":\"bye\",\
             \"reason\":\"error\",\"code\":\"{code}\",\"text\":\"{text}\"}}}}\n"
        )
    };
    let silent = line("P0006", "timeout: no hello within 5000 ms");
    assert_eq!(
        replay("silent", &silent, "scripted"),
        ok("replay ok: 0 messages\n\
            note: seq 1 not compared: P0006 comes from the connection\n")
    );
    // Any other answer needs a message before it.
    let (code, _, stderr) = replay("orphan", &line("P0013", "x"), "scripted");
    assert_eq!(code, Some(1));
    assert!(
        stderr.starts_with("error EMU034: replay differs at seq 1: expected {\"type\":\"bye\"")
            && stderr.ends_with(", got no message\n"),
        "{stderr}"
    );
}

#[test]
fn trace_of_another_target_is_emu031() {
    let (text, _) = record("target", "json", &[], &demo);
    let other = text.replace("\"id\":\"scripted\"", "\"id\":\"atmega328p\"");
    assert_ne!(other, text);
    assert_eq!(
        replay("target-other", &other, "scripted"),
        failed("error EMU031: trace is for target 'atmega328p', not 'scripted'\n")
    );
}

#[test]
fn broken_trace_line_is_emu032() {
    let (text, _) = record("broken", "json", &[], &demo);
    let mut lines: Vec<&str> = text.lines().collect();
    let half = &lines[2][..20];
    lines[2] = half;
    assert_eq!(
        replay("broken-json", &lines.join("\n"), "scripted"),
        failed("error EMU032: trace line 3 is not valid JSON\n")
    );
    // Valid JSON, but a line is missing.
    let gap: Vec<&str> = text
        .lines()
        .enumerate()
        .filter(|(i, _)| *i != 2)
        .map(|(_, line)| line)
        .collect();
    assert_eq!(
        replay("broken-gap", &gap.join("\n"), "scripted"),
        failed("error EMU032: trace line 3 is no trace record: 'seq'\n")
    );
    assert_eq!(
        replay("broken-empty", "", "scripted"),
        failed("error EMU032: trace line 1 is missing: the trace has no messages\n")
    );
}

#[test]
fn unwritable_trace_is_emu030_before_listening() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("no-such-folder/t.jsonl");
    let path = path.to_str().unwrap();
    let (code, stdout, stderr) = run(&["serve", "--target", "scripted", "--trace", path]);
    assert_eq!((code, stdout.as_str()), (Some(1), ""));
    assert!(
        stderr.starts_with(&format!("error EMU030: cannot write trace '{path}': ")),
        "{stderr}"
    );
    let (code, _, stderr) = run(&["replay", path, "--target", "scripted"]);
    assert_eq!(code, Some(1));
    assert!(
        stderr.starts_with(&format!("error EMU030: cannot read trace '{path}': ")),
        "{stderr}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn full_disk_ends_the_session_with_emu030() {
    let args = ["serve", "--target", "scripted", "--trace", "/dev/full"];
    let mut child = spawn_in(Path::new("."), &args);
    let spec = read_listening(&mut child).unwrap();
    let mut client = Client::connect(&spec, Encoding::Cbor);
    client.send(&Client::engine_hello((0, 0), &[]));
    // TC-010-1: the reason comes as `bye` `P0014` (emu#010).
    let reason = client.expect_endpoint_error();
    assert!(
        reason.starts_with("EMU030: cannot write trace '/dev/full': "),
        "{reason}"
    );
    let (code, _, stderr) = finish(child);
    assert_eq!(code, Some(1));
    assert!(
        stderr.starts_with("error EMU030: cannot write trace '/dev/full': "),
        "{stderr}"
    );
}

#[test]
fn stats_count_messages_and_bytes_per_type() {
    let (text, _) = record("stats", "json", &[], &demo);
    let path = file("stats");
    let path = path.to_str().unwrap();
    let trace = Trace::parse(text.as_bytes()).unwrap();
    let bytes = |seq: usize| trace.records[seq - 1].bytes;
    let total: u64 = trace.records.iter().map(|r| r.bytes).sum();
    let (code, json, _) = run(&["trace", "stats", path, "--json"]);
    assert_eq!(code, Some(0));
    assert!(
        json.starts_with(&format!(
            "{{\"messages\":7,\"bytes\":{total},\"first_ps\":0,\"last_ps\":{},\"types\":[\
             {{\"type\":\"advance\",\"dir\":\"in\",\"count\":1,\"bytes\":35}},",
            trace.records[6].sim_t_ps
        )),
        "{json}"
    );
    for (kind, dir, seq) in [("hello", "in", 1), ("hello", "out", 2), ("edge", "out", 5)] {
        let entry = format!(
            "{{\"type\":\"{kind}\",\"dir\":\"{dir}\",\"count\":1,\"bytes\":{}}}",
            bytes(seq)
        );
        assert!(json.contains(&entry), "{entry} not in {json}");
    }
    let (code, report, _) = run(&["trace", "stats", path]);
    assert_eq!(code, Some(0));
    assert!(
        report.starts_with(&format!("7 messages, {total} bytes, 0 to ")),
        "{report}"
    );
    assert!(
        report.contains(&format!(
            "\nlargest messages\nseq 2: hello out, {} bytes\n",
            bytes(2)
        )),
        "{report}"
    );
}

#[test]
fn wrong_trace_arguments_are_emu006() {
    let serve = ["serve", "--target", "scripted"];
    let with = |extra: &[&'static str]| -> Vec<&'static str> {
        serve.iter().chain(extra).copied().collect()
    };
    for (args, text) in [
        (
            with(&["--trace-wall"]),
            "'--trace-wall' needs '--trace <file>'",
        ),
        (
            with(&["--trace-max-msg-bytes", "9"]),
            "'--trace-max-msg-bytes' needs '--trace <file>'",
        ),
        (
            with(&["--trace", "t", "--trace-max-msg-bytes", "x"]),
            "invalid value 'x' for '--trace-max-msg-bytes'",
        ),
        (vec!["replay", "--target", "scripted"], "missing trace file"),
        (vec!["replay", "t"], "missing option '--target'"),
        (
            vec!["replay", "t", "--listen", "x"],
            "unexpected argument '--listen'",
        ),
        (vec!["trace"], "'trace' needs the command 'stats'"),
        (vec!["trace", "stats"], "missing trace file"),
        (vec!["trace", "stats", "t", "x"], "unexpected argument 'x'"),
    ] {
        assert_eq!(
            run(&args),
            (
                Some(2),
                String::new(),
                format!("error EMU006: {text}; see 'lohuwika-emu --help'\n")
            ),
            "{args:?}"
        );
    }
}
