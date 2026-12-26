// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Helpers shared by `package.rs` (`scripts/package.sh`) and
//! `package_windows.rs` (`scripts/package.ps1`), emu#018.

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Files of `renode/` in the repository (platform files and models).
pub const RENODE: [&str; 4] = [
    "lohuwika.resc",
    "stm32f4.repl",
    "stm32g0.repl",
    "Stm32Usart.cs",
];

pub fn script_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts")
}

/// Runs `git` in `dir` with a fixed author, date and line endings.
pub fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .env("GIT_COMMITTER_DATE", "2026-01-02T03:04:05Z")
        .env("GIT_AUTHOR_DATE", "2026-01-02T03:04:05Z")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Relative paths (with `/`) of every file below `dir`, sorted.
pub fn listing(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        for entry in fs::read_dir(next).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let rel = path.strip_prefix(dir).unwrap().to_string_lossy();
                found.push(rel.replace('\\', "/"));
            }
        }
    }
    found.sort();
    found
}

/// `"path" -> ("sha256", size)` of `manifest.json`, plus name, version and
/// platform. Small parser: the file is written by `package_zip.py`.
pub fn manifest(text: &str) -> (Vec<String>, BTreeMap<String, (String, u64)>) {
    let field = |line: &str| {
        line.split_once(": ")
            .map(|(_, value)| value.trim_end_matches(',').trim_matches('"').to_string())
            .unwrap()
    };
    let mut head = Vec::new();
    let mut files = BTreeMap::new();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("\"name\"")
            || line.starts_with("\"version\"")
            || line.starts_with("\"platform\"")
        {
            head.push(field(line));
        }
        if line.starts_with("\"path\"") {
            files.insert(
                field(line),
                (field(lines[i + 1]), field(lines[i + 2]).parse().unwrap()),
            );
        }
    }
    (head, files)
}
