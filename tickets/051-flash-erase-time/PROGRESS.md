# 051 - Progress

Updated: 2026-12-19 16:10 UTC

## State

QEMU patch `0016`, tests and docs done. Sector erase 45.1 ms (ESP32), 45.2 ms
(S3). First full run:
568 passed, 1 failed (upload cut at a fixed time, TC-051-2). Second run pending.

## Next step

Full run, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-19: typical times of W25Q and GD25Q: 4 KiB 45 ms, 32 KiB 120 ms,
  150 ms per 64 KiB. Maximum times and wear-dependent times: not modelled.
- 2026-12-19: only erases take time. Page program: not part of this ticket.
- 2026-12-19: content is 0xFF from the start of the erase; a power loss in an
  erase leaves no half-erased sector.

## Tests

- `en_reset_during_an_erase_boots_again` passes also with a QEMU that keeps
  the busy time over a reset: ROM and bootloader read through the cache model.

## Test changes

- TC-051-1, TC-051-2, TC-051-3: see `docs/TEST_CHANGES.md`.

## Open problems

None.
