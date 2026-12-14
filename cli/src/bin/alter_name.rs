// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Old name of the command line tool (`mspice-emu`), kept as an alias of // alter-name-fallback
//! `lohuwika-emu`. Same code, same behaviour.

#[path = "../commands.rs"]
mod commands;

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    match commands::run(std::env::args_os().skip(1), &mut std::io::stdout()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "error {}: {error}", error.code());
            ExitCode::from(error.exit_code())
        }
    }
}
