# 076 - Summary

Merged: 2026-12-20 into `dev`. Version impact: none.

## Result

Review of 072, 047, 075, 027, 026. Findings with file, kind and result:
[docs/reviews/2026-12-20-076-cleanup.md](../../../docs/reviews/2026-12-20-076-cleanup.md).
18 findings: 7 fixed (F1 to F7), 1 bug ticket (F8: 077), 10 kept with reason. No
behaviour change.

## Decisions

- 2026-12-20: files changed on the branch of a locked ticket count as locked,
  also when its `rd.md` does not name them.
- 2026-12-20: no performance change. About 9 us per simulated frame, small next
  to QEMU.

## Rejected approaches

- CRC table in `wifi/frame.rs`: 178 to 183 ms, before 178 to 181 ms. No gain.

## Tests

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on c9d0fcd | 643 passed, 0 failed, 7 ignored (same as 026 before) |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |

After c9d0fcd only the report and `tickets/` changed. Not run here: Windows,
macOS.

## Test changes

None. `uart_until` in `cli/tests/esp32/ble.rs` is a moved loop, asserts
unchanged.

## Skipped files

Locked by 009, 018, 052, 053, 063: list in the report, for the next cleanup.

## Last complete PROGRESS.md

Commit dc6f21d.
