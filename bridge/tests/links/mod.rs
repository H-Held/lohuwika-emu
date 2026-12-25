// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Link check of Markdown docs, shared by `radio_docs.rs` (emu#024) and
//! `matrix.rs` (emu#078).

use std::fs;
use std::path::Path;

/// GitHub heading anchor.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

fn anchors(markdown: &str) -> Vec<String> {
    markdown
        .lines()
        .filter_map(|l| l.strip_prefix('#'))
        .map(|l| slug(l.trim_start_matches('#')))
        .collect()
}

/// Broken relative links and anchors in `markdown`; paths relative to
/// `base`. Web links are not fetched.
pub fn broken_links(markdown: &str, base: &Path) -> Vec<String> {
    let mut broken = Vec::new();
    let mut in_code = false;
    for line in markdown.lines() {
        if line.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("](") {
            let after = &rest[start + 2..];
            let Some(end) = after.find(')') else { break };
            let target = &after[..end];
            rest = &after[end..];
            if target.starts_with("http://") || target.starts_with("https://") {
                continue;
            }
            let (file, anchor) = target.split_once('#').unwrap_or((target, ""));
            let path = if file.is_empty() {
                None
            } else {
                Some(base.join(file))
            };
            let text = match &path {
                Some(path) if !path.exists() => {
                    broken.push(target.to_string());
                    continue;
                }
                Some(_) if anchor.is_empty() => continue,
                Some(path) => fs::read_to_string(path).unwrap_or_default(),
                None => markdown.to_string(),
            };
            if !anchors(&text).contains(&anchor.to_string()) {
                broken.push(target.to_string());
            }
        }
    }
    broken
}
