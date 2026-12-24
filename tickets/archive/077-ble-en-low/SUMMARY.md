# 077 - Summary

Merged: 2026-12-20 into `dev`. Version impact: Z.

## Result

`EN` low during a Bluetooth LE frame: `radio`/`off` at the time of the edge.
Before, the state stayed `tx` to the end of the frame. `World::power_off` now
drops the frames of the node from `ble_air` too.

## Decisions

- 2026-12-20: the frame on the air still arrives (decision of 072).
- 2026-12-20: tests at library level only. `EN` from QEMU goes through the same
  `power_off`, tested in 072.

## Tests

| Check | Test in `bridge/tests/ble.rs` |
|---|---|
| C1, C2 | `power_off_during_a_frame_turns_the_radio_off_at_once`, fails without the fix |
| C3 | `power_off_between_frames_sends_nothing_more` |

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on ec6152a | 645 passed, 0 failed, 7 ignored |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |

After ec6152a only `tickets/` and `decisions/` changed. Not run here: Windows,
macOS.

## Test changes

None.

## Last complete PROGRESS.md

Commit ec6152a.
