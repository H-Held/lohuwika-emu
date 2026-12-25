// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Tests of the `yyread()` patch in `scripts/fetch-verilator.sh` (emu#068).
//! The real script runs in a temporary folder with a fake `scripts/fetch.sh`,
//! a fake source archive, and fake `flex`, C++ compiler and `autoconf`. The
//! fake `autoconf` fails, so the script stops with `FETCH005` right after the
//! patch step. Unix only, like the script.

#![cfg(unix)]
// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used)]

mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use common::{TempDir, outcome, run_in};

/// Lexer source in the fake archive.
const LEXER: &str = "// fake V3ParseLex.cpp\n";

/// Text the script appends to `V3ParseLex.cpp`.
const PATCH: &str = "\n// lohuwika (scripts/fetch-verilator.sh): flex 2.7 declares yyread().\n\
int V3LexerBase::yyread(char* buf, size_t max_size) {\n    \
return LexerInput(buf, static_cast<int>(max_size));\n}\n";

/// Lexer output of a flex that defines no `yyread()`.
const FLEX_WITHOUT_YYREAD: &str = "int yylex() { return 0; }";

/// Line of flex 2.7.20 output that defines `yyread()`.
const FLEX_WITH_YYREAD: &str = "int yyFlexLexer::yyread(char *buf, size_t max_size) {";

const FETCH005: &str =
    "error FETCH005: Verilator build failed, see downloads/verilator/build.log\n";

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/fetch-verilator.sh")
}

fn executable(dir: &TempDir, rel: &str, text: &str) -> PathBuf {
    let path = dir.file(rel, text);
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// Fake `flex`: reads its input, prints `lexer` as the generated lexer.
fn fake_flex(dir: &TempDir, rel: &str, lexer: &str) -> PathBuf {
    executable(
        dir,
        rel,
        &format!("#!/bin/sh\ncat >/dev/null\nprintf '%s\\n' '{lexer}'\n"),
    )
}

/// Work folder with `fpga/`, a fake `scripts/fetch.sh`, the fake archive and
/// `bin/` with fake `autoconf` and C++ compiler. `header_declares`: the fake
/// compiler accepts the `yyread()` probe, as with a flex 2.7 `FlexLexer.h`.
fn setup(dir: &TempDir, header_declares: bool) -> PathBuf {
    let work = dir.path().join("work");
    std::fs::create_dir_all(work.join("fpga")).unwrap();
    dir.file("work/scripts/fetch.sh", "exit 0\n");
    dir.file("src/verilator-5.054/src/V3ParseLex.cpp", LEXER);
    std::fs::create_dir_all(work.join("downloads/verilator")).unwrap();
    let archive = work.join("downloads/verilator/verilator-5.054.tar.gz");
    let (code, _, stderr) = outcome(run_in(
        Path::new("tar"),
        &[
            "-czf",
            archive.to_str().unwrap(),
            "-C",
            dir.path().join("src").to_str().unwrap(),
            "verilator-5.054",
        ],
        dir.path(),
    ));
    assert_eq!(code, Some(0), "{stderr}");
    executable(dir, "bin/autoconf", "#!/bin/sh\nexit 1\n");
    let status = if header_declares { 0 } else { 1 };
    executable(
        dir,
        "bin/cxx",
        &format!("#!/bin/sh\ncat >/dev/null\nexit {status}\n"),
    );
    work
}

/// Runs the script in `work` with `bin/` first in `PATH`; `lex` sets `LEX`.
/// Checks the `FETCH005` stop and returns the lexer source after the run.
fn run(dir: &TempDir, work: &Path, lex: Option<&Path>) -> String {
    let path = format!(
        "PATH={}:{}",
        dir.path().join("bin").display(),
        std::env::var("PATH").unwrap()
    );
    let cxx = format!("CXX={}", dir.path().join("bin/cxx").display());
    let lex = lex.map(|lex| format!("LEX={}", lex.display()));
    let script = script();
    let mut args = vec!["-u", "LEX", path.as_str(), cxx.as_str()];
    args.extend(lex.as_deref());
    args.extend(["sh", script.to_str().unwrap()]);
    let (code, stdout, stderr) = outcome(run_in(Path::new("env"), &args, work));
    assert_eq!((code, stdout.as_str()), (Some(1), ""), "{stderr}");
    assert!(stderr.ends_with(FETCH005), "{stderr}");
    std::fs::read_to_string(work.join("downloads/verilator/verilator-5.054/src/V3ParseLex.cpp"))
        .unwrap()
}

#[test]
fn adds_yyread_when_header_declares_it_and_flex_does_not_generate_it() {
    // C3: flex output without yyread(), header declares it.
    let dir = TempDir::new("verilator-patch");
    let work = setup(&dir, true);
    fake_flex(&dir, "bin/flex", FLEX_WITHOUT_YYREAD);
    assert_eq!(run(&dir, &work, None), format!("{LEXER}{PATCH}"));
}

#[test]
fn no_yyread_when_flex_generates_it() {
    // C1 (emu#068): flex 2.7.20 writes yyread() itself; a second one fails.
    let dir = TempDir::new("verilator-flex2720");
    let work = setup(&dir, true);
    fake_flex(&dir, "bin/flex", FLEX_WITH_YYREAD);
    assert_eq!(run(&dir, &work, None), LEXER);
}

#[test]
fn no_yyread_when_header_does_not_declare_it() {
    // C2 (R2): flex 2.6.4 header has no yyread(); output without it.
    let dir = TempDir::new("verilator-flex264");
    let work = setup(&dir, false);
    fake_flex(&dir, "bin/flex", FLEX_WITHOUT_YYREAD);
    assert_eq!(run(&dir, &work, None), LEXER);
}

#[test]
fn probe_uses_lex_when_set() {
    // Verilator's configure runs $LEX; the probe asks the same program.
    let dir = TempDir::new("verilator-lex");
    let work = setup(&dir, true);
    fake_flex(&dir, "bin/flex", FLEX_WITHOUT_YYREAD);
    let lex = fake_flex(&dir, "other/flex", FLEX_WITH_YYREAD);
    assert_eq!(run(&dir, &work, Some(&lex)), LEXER);
}
