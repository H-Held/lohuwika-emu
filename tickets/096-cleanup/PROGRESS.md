# 096 - Progress

Updated: 2026-12-25 11:20 UTC

## State

Review started. Base commit: `dev` `fbe9f28`.

Scope: code of 091, 086, 087, 088, 089 (Related) and of 080, 092, 056, 085,
070, 073 (merged while cleanup 093 ran). Carried over from cleanup 093: F4,
F5, F6, F10, F12, F16.

Locked at the start (read only): 090 (`qemu/patches/`,
`cli/tests/esp32/matrix.rs`, and on its branch `bridge/src/qemu.rs`,
`bridge/src/qemu_reference.rs`, `cli/tests/esp32/classic.rs`, docs), 018
(stale; `scripts/`, `docs/`, `CHANGELOG.md`, `THIRD_PARTY.md`, and on its
branch `bridge/src/line_child.rs`, `cli/tests/esp32.rs` and more).

Review done. Findings list (33): `docs/reviews/2026-12-25-096-cleanup.md`.
8 fixed (F1 to F5, F8, F9, F10), F13 fixed earlier by emu#087, bugs Q3 to Q5
in emu#097 and Q6 in emu#098 (pushed to `dev`), 20 kept with reason.
Benchmark of F8 done (no change).

## Next step

Full run with hold.sh, then merge.

## Decisions and assumptions

- 2026-12-25: QEMU patches not refactored: 090 locks `qemu/patches/`, and a
  rebuild of the shared QEMU for duplication alone is not worth it (Q7).
- 2026-12-25: `cli/tests/esp32/sleep.rs` changed (F9) although 094 changes
  the file on its branch: 094 is blocked, not locked, and its hunks are
  elsewhere.
- 2026-12-25: no CHANGELOG entry: no user-visible change, and
  `CHANGELOG.md` is in the areas of 018 (as cleanup 093).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | ok |
| `cargo test --release --locked -p lohuwika-emu-bridge --test wifi` | `ok. 35 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu-bridge --lib` | `ok. 140 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu --test avr -- pwm` | `ok. 10 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- sleep:: memory_matrix::model memory_matrix::speed_medium` | `ok. 16 passed; 0 failed` |

## Test changes

None.

## Open problems
