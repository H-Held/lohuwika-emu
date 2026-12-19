# 060 - Progress

Updated: 2026-12-19 12:12 UTC

## State

Fix and unit tests done (C1 to C3 with a fake chip).

## Next step

QEMU build, then all fast and `speed_medium` tests, merge.

## Decisions and assumptions

- 2026-12-19: a byte that began at or before the rollback time is not sent again. QEMU (`discard` in `lohuwika_emu_core.c`) drops only bytes that start later; sending it again would double it. Differs from the assumption in `rd.md`.
- 2026-12-19: C3 runs against the fake chip, which drops bytes at a wrong baud. QEMU gets only time and byte, no baud, so it cannot show this bug.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --lib upload::` on base code | 16 passed, 1 failed (bug shown) |
| same with the fix | 17 passed, 0 failed |

## Test changes

None.

## Open problems

None.
