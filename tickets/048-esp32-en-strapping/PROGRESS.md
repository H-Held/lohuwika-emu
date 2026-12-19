# 048 - Progress

Updated: 2026-12-19 15:30 UTC

## State

QEMU patch `0015`, pin table, tests and docs done. New tests: pass on the new
QEMU, all fail on the old one. Full run on the branch pending.

## Next step

Full run, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-19: GPIO4 is latched too: bit 2 of `GPIO_STRAP` (TRM).
- 2026-12-19: default `GPIO_STRAP` 0x13 (GPIO5 has a pull-up), QEMU had 0x12.
- 2026-12-19: GPIO0 low with GPIO2 high is no error: the ROM decides.
- 2026-12-19: GPIO12 high is `EMU050`. The chip would loop in `flash read
  err`; an error names the reason. Efuses that fix the supply: not modelled.

- 2026-12-19: first test run: no ROM banner in download mode. Cause: ROM
  polls `SLC_0TX_LINK` bit 31 (SDIO slave DMA parked), the quiet device read
  0. The SLC link registers now read PARK.
- 2026-12-19: new tests without the client's 100 ms check after `stopped`
  (104 s of waiting for 5 tests); `classic.rs` keeps that check.

## Test changes

- TC-048-1, TC-048-2, TC-048-3: see `docs/TEST_CHANGES.md`.

## Open problems

None.
