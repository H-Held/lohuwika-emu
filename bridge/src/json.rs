// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! JSON strings for the reports (`mem`) and the radio trace (`radio`).

use std::fmt::Write as _;

/// `text` as a JSON string with quotes.
pub(crate) fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_quotes_backslash_and_control_characters() {
        assert_eq!(json_string("dram \u{e4}"), "\"dram \u{e4}\"");
        assert_eq!(
            json_string("a\"b\\c\n\u{1}"),
            "\"a\\\"b\\\\c\\u000a\\u0001\""
        );
    }
}
