# 088 - Progress

Updated: 2026-12-25 07:55 UTC

## State

Started. Design read: ESP32 I2C model (`hw/i2c/esp32_i2c.c`) runs a
transaction at once and has no pin output; the ESP32-S3 machine has no I2C
model.

## Next step

Patch `0026`: timed SCL/SDA waveform in `esp32_i2c.c`, output through the
GPIO matrix signal callback; ESP32-S3 variant (opcodes, 8 commands, clock
divider) in both machines.

## Decisions and assumptions

- 2026-12-25: patch number 0026. 0023, 0024 and 0025 are on the branches of
  emu#091, emu#086 and emu#087.

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
