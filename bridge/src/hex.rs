// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Bytes as hex text.

/// Two lower case digits per byte.
pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Reverse of [`hex`], either case. `None`: odd length or no hex digits.
pub(crate) fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(text.get(at..at + 2)?, 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_to_hex_and_back() {
        assert_eq!(hex(&[0x00, 0x0a, 0xff]), "000aff");
        assert_eq!(hex(&[]), "");
        assert_eq!(unhex("000aFF"), Some(vec![0x00, 0x0a, 0xff]));
    }

    #[test]
    fn other_text_is_refused() {
        for text in ["0", "0g", "0a ", "\u{e4}"] {
            assert_eq!(unhex(text), None, "{text:?}");
        }
    }
}
