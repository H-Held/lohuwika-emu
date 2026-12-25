# 087 - Progress

Updated: 2026-12-25 06:40 UTC

## State

Started. Plan: new QEMU patch `0025-esp32-open-drain-release.patch` in the
GPIO model (`hw/gpio/esp32_gpio.c`): a pad with `GPIO_PINn_PAD_DRIVER` and
output 1 reads the level outside (engine or pull-up) in `GPIO_IN`.

## Next step

Write the patch, build QEMU in the ticket's own downloads tree, run the gap
tests of 087.

## Decisions and assumptions

- 2026-12-25: patch number 0025: 0023 belongs to emu#091, 0024 to emu#086
  (branch `ticket/086-esp32-pad-pulls`). The patch must apply with and
  without 0024, because 0024 changes the same function.
- 2026-12-25: R3: the protocol (LoHuWiKa `docs/protocol/DRAFT.md`, section
  6 and `edge`) has only levels 0 and 1 and no released state, so the
  endpoint keeps reporting 1 for a released pin. No protocol change here.

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None yet.

## Open problems
