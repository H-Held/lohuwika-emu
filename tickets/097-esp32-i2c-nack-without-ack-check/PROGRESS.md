# 097 - Progress

Updated: 2026-12-25 11:30 UTC

## State

Started. Worktree with its own QEMU build tree (other downloads linked).

## Next step

Test firmware `examples/esp32/i2c_wire` (raw I2C registers) and tests in a
new file `cli/tests/esp32/i2c_wire.rs`; run them on the QEMU of `dev` (must
fail), then fix `qemu/patches/0027-esp32-i2c-pins.patch`.

## Decisions and assumptions

- 2026-12-25: change 0027 in place (it is the code of 088, this ticket's
  model), no new patch. Reason: one place for the model.

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
