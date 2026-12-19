// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Protocol trace (emu#012): one JSON line per message of a session, its
//! replay against an endpoint, and statistics. Format: `docs/trace.md`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use crate::Error;
use crate::json::json_string;
use crate::protocol::item::{self, Item};
use crate::protocol::{
    ByeReason, Code, Encoding, Endpoint, Failure, Message, ProtocolError, Role, encode,
};

/// Longest message text in a difference report, in characters.
const SHOWN: usize = 1000;
/// Number of messages in `Stats::largest`.
const LARGEST: usize = 5;

fn write_error(path: &str, error: &std::io::Error) -> Error {
    Error::Trace {
        code: "EMU030",
        text: format!("cannot write trace '{path}': {error}"),
    }
}

/// `EMU032`: line `line` of a trace cannot be used.
fn bad_line(line: usize, reason: &str) -> Error {
    Error::Trace {
        code: "EMU032",
        text: format!("trace line {line} {reason}"),
    }
}

/// Direction of a message, seen from the endpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dir {
    /// From the engine.
    In,
    /// To the engine.
    Out,
}

impl Dir {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::In => "in",
            Self::Out => "out",
        }
    }
}

/// How a trace is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraceOptions {
    /// Adds `wall_ms`, the time since the trace was opened.
    pub wall: bool,
    /// Longest `msg` in bytes of JSON text; longer ones are cut. 0: no limit.
    pub max_msg_bytes: usize,
}

/// Writes the messages of one session ([`Endpoint::set_trace`]).
pub struct TraceWriter {
    path: String,
    out: Box<dyn Write + Send>,
    options: TraceOptions,
    opened: Instant,
    seq: u64,
}

impl std::fmt::Debug for TraceWriter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TraceWriter")
            .field("path", &self.path)
            .field("seq", &self.seq)
            .finish_non_exhaustive()
    }
}

impl TraceWriter {
    /// Creates or replaces the file.
    ///
    /// # Errors
    ///
    /// `EMU030` if the file cannot be written.
    pub fn create(path: &Path, options: TraceOptions) -> Result<Self, Error> {
        let shown = path.display().to_string();
        let file = File::create(path).map_err(|error| write_error(&shown, &error))?;
        Ok(Self::new(&shown, Box::new(BufWriter::new(file)), options))
    }

    /// Trace into `out`; `name` stands for the path in errors.
    pub fn new(name: &str, out: Box<dyn Write + Send>, options: TraceOptions) -> Self {
        Self {
            path: name.to_string(),
            out,
            options,
            opened: Instant::now(),
            seq: 0,
        }
    }

    /// A received frame payload. A payload that is no data item is not a
    /// message and is not recorded.
    pub(crate) fn received(
        &mut self,
        payload: &[u8],
        encoding: Encoding,
        t: u64,
    ) -> Result<(), Error> {
        let (item, framing) = match encoding {
            Encoding::Cbor => (item::from_cbor(payload), 4),
            Encoding::Json => (item::from_json(payload), 1),
        };
        let Ok(item) = item else { return Ok(()) };
        self.record(Dir::In, t, payload.len() + framing, &item)?;
        self.flush()
    }

    /// Messages that were sent together.
    pub(crate) fn sent(
        &mut self,
        messages: &[Message],
        encoding: Encoding,
        t: u64,
    ) -> Result<(), Error> {
        for message in messages {
            let bytes = encode(message, encoding).len();
            self.record(Dir::Out, t, bytes, &message.to_item())?;
        }
        self.flush()
    }

    fn record(&mut self, dir: Dir, t: u64, bytes: usize, item: &Item) -> Result<(), Error> {
        self.seq += 1;
        let mut line = format!(
            "{{\"seq\":{},\"dir\":\"{}\",\"sim_t_ps\":{t},\"bytes\":{bytes}",
            self.seq,
            dir.as_str()
        );
        if self.options.wall {
            let _ = write!(line, ",\"wall_ms\":{}", self.opened.elapsed().as_millis());
        }
        let msg = item::to_json(item);
        let max = self.options.max_msg_bytes;
        if max != 0 && msg.len() > max {
            let cut = msg.floor_char_boundary(max);
            let _ = write!(
                line,
                ",\"truncated\":true,\"type\":{},\"msg\":{}",
                json_string(type_of(item).unwrap_or_default()),
                json_string(&msg[..cut])
            );
        } else {
            let _ = write!(line, ",\"msg\":{msg}");
        }
        line.push_str("}\n");
        self.out
            .write_all(line.as_bytes())
            .map_err(|error| write_error(&self.path, &error))
    }

    fn flush(&mut self) -> Result<(), Error> {
        self.out
            .flush()
            .map_err(|error| write_error(&self.path, &error))
    }
}

fn field<'a>(item: &'a Item, name: &str) -> Option<&'a Item> {
    match item {
        Item::Map(map) => map.iter().find(|(key, _)| key == name).map(|(_, v)| v),
        _ => None,
    }
}

fn text<'a>(item: &'a Item, name: &str) -> Option<&'a str> {
    match field(item, name) {
        Some(Item::Text(text)) => Some(text),
        _ => None,
    }
}

fn number(item: &Item, name: &str) -> Option<u64> {
    match field(item, name) {
        Some(Item::Int(value)) => u64::try_from(*value).ok(),
        _ => None,
    }
}

fn type_of(item: &Item) -> Option<&str> {
    text(item, "type")
}

/// One line of a trace.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    pub seq: u64,
    pub dir: Dir,
    pub sim_t_ps: u64,
    /// Bytes on the wire, with the frame.
    pub bytes: u64,
    /// Message type; empty if the message had none.
    pub kind: String,
    /// `None`: cut by `--trace-max-msg-bytes`.
    pub msg: Option<Item>,
}

/// A trace file in memory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trace {
    pub records: Vec<Record>,
}

impl Trace {
    /// # Errors
    ///
    /// `EMU030` if the file cannot be read, `EMU032` for a line that is no
    /// trace record.
    pub fn read(path: &Path) -> Result<Self, Error> {
        let bytes = std::fs::read(path).map_err(|error| Error::Trace {
            code: "EMU030",
            text: format!("cannot read trace '{}': {error}", path.display()),
        })?;
        Self::parse(&bytes)
    }

    /// # Errors
    ///
    /// `EMU032` for a line that is no trace record.
    pub fn parse(bytes: &[u8]) -> Result<Self, Error> {
        let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
        if bytes.is_empty() {
            return Err(bad_line(1, "is missing: the trace has no messages"));
        }
        let mut records = Vec::new();
        for (index, line) in bytes.split(|byte| *byte == b'\n').enumerate() {
            let number = index + 1;
            let item = item::from_json(line).map_err(|_| bad_line(number, "is not valid JSON"))?;
            records.push(record(&item, number)?);
        }
        Ok(Self { records })
    }

    /// Target that the endpoint named in its `hello`.
    pub fn target(&self) -> Option<&str> {
        let hello = self
            .records
            .iter()
            .find(|r| r.dir == Dir::Out && r.kind == "hello")?;
        match field(hello.msg.as_ref()?, "targets") {
            Some(Item::List(targets)) => text(targets.first()?, "id"),
            _ => None,
        }
    }

    /// Checks that the trace can be replayed on `target`.
    ///
    /// # Errors
    ///
    /// `EMU031` for a trace of another target, `EMU032` for a cut message.
    pub fn check_replay(&self, target: &str) -> Result<(), Error> {
        if let Some(at) = self.records.iter().position(|r| r.msg.is_none()) {
            return Err(bad_line(
                at + 1,
                "has a cut message (--trace-max-msg-bytes) and cannot be replayed",
            ));
        }
        match self.target() {
            Some(traced) if traced != target => Err(Error::Trace {
                code: "EMU031",
                text: format!("trace is for target '{traced}', not '{target}'"),
            }),
            _ => Ok(()),
        }
    }

    pub fn stats(&self) -> Stats {
        let mut types: BTreeMap<(String, Dir), (u64, u64)> = BTreeMap::new();
        for r in &self.records {
            let entry = types.entry((r.kind.clone(), r.dir)).or_default();
            entry.0 += 1;
            entry.1 += r.bytes;
        }
        let mut largest = self.records.clone();
        largest.sort_by(|a, b| b.bytes.cmp(&a.bytes).then(a.seq.cmp(&b.seq)));
        largest.truncate(LARGEST);
        let times = || self.records.iter().map(|r| r.sim_t_ps);
        Stats {
            messages: self.records.len() as u64,
            bytes: self.records.iter().map(|r| r.bytes).sum(),
            first_ps: times().min().unwrap_or(0),
            last_ps: times().max().unwrap_or(0),
            types: types
                .into_iter()
                .map(|((kind, dir), (count, bytes))| TypeStats {
                    kind,
                    dir,
                    count,
                    bytes,
                })
                .collect(),
            largest,
        }
    }
}

fn record(item: &Item, line: usize) -> Result<Record, Error> {
    let wrong = |name: &str| bad_line(line, &format!("is no trace record: '{name}'"));
    let count = |name: &str| number(item, name).ok_or_else(|| wrong(name));
    let seq = count("seq")?;
    if seq != line as u64 {
        return Err(wrong("seq"));
    }
    let dir = match text(item, "dir") {
        Some("in") => Dir::In,
        Some("out") => Dir::Out,
        _ => return Err(wrong("dir")),
    };
    let msg = field(item, "msg").ok_or_else(|| wrong("msg"))?;
    let cut = field(item, "truncated") == Some(&Item::Bool(true));
    let kind = type_of(if cut { item } else { msg }).unwrap_or_default();
    Ok(Record {
        seq,
        dir,
        sim_t_ps: count("sim_t_ps")?,
        bytes: count("bytes")?,
        kind: kind.to_string(),
        msg: (!cut).then(|| msg.clone()),
    })
}

/// Count and bytes of one message type in one direction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeStats {
    pub kind: String,
    pub dir: Dir,
    pub count: u64,
    pub bytes: u64,
}

/// Result of [`Trace::stats`].
#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    pub messages: u64,
    pub bytes: u64,
    pub first_ps: u64,
    pub last_ps: u64,
    /// By type, then direction.
    pub types: Vec<TypeStats>,
    /// Largest messages first.
    pub largest: Vec<Record>,
}

impl Stats {
    /// Report for people.
    pub fn text(&self) -> String {
        let mut out = format!(
            "{} messages, {} bytes, {} to {} ps\n\n",
            self.messages, self.bytes, self.first_ps, self.last_ps
        );
        let _ = writeln!(
            out,
            "{:<12}{:<5}{:>10}{:>14}",
            "type", "dir", "count", "bytes"
        );
        for t in &self.types {
            let _ = writeln!(
                out,
                "{:<12}{:<5}{:>10}{:>14}",
                t.kind,
                t.dir.as_str(),
                t.count,
                t.bytes
            );
        }
        out.push_str("\nlargest messages\n");
        for r in &self.largest {
            let _ = writeln!(
                out,
                "seq {}: {} {}, {} bytes",
                r.seq,
                r.kind,
                r.dir.as_str(),
                r.bytes
            );
        }
        out
    }

    pub fn json(&self) -> String {
        let types: Vec<String> = self
            .types
            .iter()
            .map(|t| {
                format!(
                    "{{\"type\":{},\"dir\":\"{}\",\"count\":{},\"bytes\":{}}}",
                    json_string(&t.kind),
                    t.dir.as_str(),
                    t.count,
                    t.bytes
                )
            })
            .collect();
        let largest: Vec<String> = self
            .largest
            .iter()
            .map(|r| {
                format!(
                    "{{\"seq\":{},\"type\":{},\"dir\":\"{}\",\"bytes\":{}}}",
                    r.seq,
                    json_string(&r.kind),
                    r.dir.as_str(),
                    r.bytes
                )
            })
            .collect();
        format!(
            "{{\"messages\":{},\"bytes\":{},\"first_ps\":{},\"last_ps\":{},\
             \"types\":[{}],\"largest\":[{}]}}",
            self.messages,
            self.bytes,
            self.first_ps,
            self.last_ps,
            types.join(","),
            largest.join(",")
        )
    }
}

/// Result of a replay without difference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replayed {
    /// Messages sent to the endpoint or compared with its answer.
    pub messages: u64,
    /// Why the last messages of the trace were not compared.
    pub note: Option<String>,
}

/// The endpoint's version is not part of the behaviour: a trace stays valid
/// for the next release.
fn comparable(item: &Item) -> String {
    let mut item = item.clone();
    if type_of(&item) == Some("hello")
        && let Item::Map(map) = &mut item
    {
        map.retain(|(key, _)| key != "software");
    }
    item::to_json(&item)
}

fn shown(text: Option<&str>) -> String {
    match text {
        None => "no message".to_string(),
        Some(text) => match text.char_indices().nth(SHOWN) {
            Some((end, _)) => format!("{}... ({} bytes)", &text[..end], text.len()),
            None => text.to_string(),
        },
    }
}

/// Sends every `in` message of `trace` to `endpoint` and compares every
/// answer.
///
/// Not compared: an error the connection caused and not a message (timeout
/// `P0006`, broken frame), and missing answers at the end of a trace whose
/// connection was lost. [`Replayed::note`] names them. An error of the
/// emulator is an answer too (`bye` `P0014`).
///
/// # Errors
///
/// `EMU034` at the first difference.
pub fn replay(trace: &Trace, endpoint: &mut Endpoint) -> Result<Replayed, Error> {
    let records = &trace.records;
    let mut at = 0;
    let done = |at: usize, note: Option<String>| {
        Ok(Replayed {
            messages: at as u64,
            note,
        })
    };
    while let Some(sent) = records.get(at) {
        let answers = records[at..]
            .iter()
            .skip(1)
            .take_while(|r| r.dir == Dir::Out)
            .count();
        let Some(item) = sent.msg.as_ref().filter(|_| sent.dir == Dir::In) else {
            // An `out` without a message before it: the session ended on its
            // own before the first message.
            return match connection_error(sent) {
                Some(note) if at + 1 == records.len() => done(at, Some(note)),
                _ => Err(difference(sent.seq, sent.msg.as_ref(), None)),
            };
        };
        let got = answer(endpoint, item);
        let expected = &records[at + 1..=at + answers];
        at += 1;
        let last = at + answers == records.len();
        if last && answers == 0 && !got.is_empty() && !got.iter().any(is_emulator_error) {
            return done(
                at,
                Some("the trace ends before the last answer (connection lost)".to_string()),
            );
        }
        for index in 0..got.len().max(answers) {
            let want = expected.get(index);
            let have = got.get(index).map(Message::to_item);
            if let (Some(want), None) = (want, &have)
                && last
                && index + 1 == answers
                && let Some(note) = connection_error(want)
            {
                return done(at + index, Some(note));
            }
            let wanted = want.and_then(|r| r.msg.as_ref());
            if wanted.map(comparable) != have.as_ref().map(comparable) {
                let seq = (at + index + 1) as u64;
                return Err(difference(seq, wanted, have.as_ref()));
            }
        }
        at += answers;
    }
    done(at, None)
}

/// Answers of the endpoint to one message, as the session sends them.
fn answer(endpoint: &mut Endpoint, item: &Item) -> Vec<Message> {
    let handled = Message::from_item(item, Role::Engine)
        .map_err(Failure::Protocol)
        .and_then(|message| endpoint.handle(message));
    let error = match handled {
        Ok((replies, _)) => return replies,
        Err(Failure::Protocol(error)) => error,
        Err(Failure::Adapter(error)) => ProtocolError::endpoint_error(&error),
    };
    endpoint.close();
    vec![Message::bye_error(&error)]
}

fn is_emulator_error(message: &Message) -> bool {
    matches!(message, Message::Bye(ByeReason::Error { code, .. }) if code == Code::P0014.as_str())
}

/// `bye` with an error that comes from the connection: timeout, or a frame
/// that is no message and so not in the trace.
fn connection_error(record: &Record) -> Option<String> {
    if record.kind != "bye" {
        return None;
    }
    let code = text(record.msg.as_ref()?, "code").and_then(Code::parse)?;
    matches!(code, Code::P0004 | Code::P0005 | Code::P0006).then(|| {
        format!(
            "seq {} not compared: {} comes from the connection",
            record.seq,
            code.as_str()
        )
    })
}

fn difference(seq: u64, expected: Option<&Item>, got: Option<&Item>) -> Error {
    let json = |item: Option<&Item>| item.map(item::to_json);
    Error::Trace {
        code: "EMU034",
        text: format!(
            "replay differs at seq {seq}: expected {}, got {}",
            shown(json(expected).as_deref()),
            shown(json(got).as_deref())
        ),
    }
}
