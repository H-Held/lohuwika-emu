# 071 - Summary

Merged: 2026-12-19 into `dev`. Version impact: none.

## Result

Review of 049, 048, 051, 054, 064. Findings with file, kind and result:
[docs/reviews/2026-12-19-071-cleanup.md](../../../docs/reviews/2026-12-19-071-cleanup.md).
13 findings: 4 fixed (F1 to F4), 1 bug ticket (F5: 072), 8 kept with reason. No
behaviour change.

## Decisions

- 2026-12-19: the shared helpers of `classic_en.rs` and `upload.rs` stay:
  `upload.rs` is locked by 052 and 053.
- 2026-12-19: no change of a QEMU patch for style only: users would have to
  build QEMU again.
- 2026-12-19: no benchmark: one comparison per frame less, nothing else in
  running code.

## Tests

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on 44e9ad5 | 580 passed, 0 failed, 8 ignored (same as 064 before) |

Not run here: Windows, macOS.

## Test changes

None. `trace_field` in `bridge/tests/wifi.rs` is a moved helper, asserts
unchanged.

## Skipped files

Locked by 009, 018, 052, 053: list in the report, for the next cleanup.

## Last complete PROGRESS.md

Commit 44e9ad5.
