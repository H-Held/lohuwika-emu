# 077 - Progress

Updated: 2026-12-20

## State

Fixed: `World::power_off` also drops the frames of the node from `ble_air`.
C1 to C3 in `bridge/tests/ble.rs`.

## Next step

Full run, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-20: the frame on the air still arrives (decision of 072).
- 2026-12-20: tests at library level only. `EN` from QEMU goes through the same
  `power_off`, tested in 072.

## Tests

| Command | Result |
|---|---|
| `ble` without the fix | `power_off_during_a_frame_turns_the_radio_off_at_once` fails: no state instead of `off` at 50 us |
| `ble`, `espnow`, `wifi` with the fix | 13, 9, 31 passed, 0 failed |
| fmt, clippy, deny | ok |

## Test changes

None.

## Open problems

None.
