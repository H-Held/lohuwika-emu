# 060 - Summary

- Result: upload bytes given to the chip again after a rollback keep time, baud and format.
- Merged into: dev
- Version impact: Z
- Last complete progress: commit `d3dbc30`, `tickets/060-upload-resend-baud/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | A byte that began at or before the rollback time is not sent again (differs from the assumption in `rd.md`) | QEMU drops only bytes that start later (`discard` in `lohuwika_emu_core.c`); again would double it |
| 2026-12-19 | C1 to C3 run against a fake chip that drops bytes at a wrong baud | QEMU gets only time and byte, no baud: it cannot show this bug |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --lib upload::` on base code | 16 passed, 1 failed (bug shown) |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 367 passed, 0 failed, 3 ignored |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- --skip speed_slow` (QEMU built locally, with `upload.rs`) | 112 passed, 0 failed, 8 ignored |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

None.

## Not verified, open points

- `speed_medium` tests of the AVR, STM32 and RTL targets not run (code not touched); Windows only in CI.
