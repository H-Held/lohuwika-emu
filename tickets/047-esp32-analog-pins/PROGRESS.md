# 047 - Progress

Updated: 2026-12-19 20:15 UTC

## State

- One-shot ADC of both chips done: patch `0021`, hook `lohuwika_emu_sample`,
  `adc` mode and `sample` in `bridge/src/qemu.rs`, example `examples/esp32-adc`,
  8 tests in `cli/tests/esp32/adc.rs`, 2 in `bridge/tests/abi.rs`,
  `docs/adc.md`.

## Next step

Full run, new tickets 074 and 075, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-19: DAC and touch not here: the protocol has no message for them
  (DRAFT.md: "Analog outputs (DAC): no message yet"), R1 asks only for `adc`.
  New ticket 074.
- 2026-12-19: DMA conversions, calibration values of the ESP32-S3, ADC2 lock
  with Wi-Fi: new ticket 075.
- 2026-12-19: the model is a new file inside patch `0021`, not in `qemu/hooks/`:
  `scripts/build-qemu.sh` belongs to locked ticket 018.
- 2026-12-19: ESP32 curve: offset and span per attenuation fitted to the
  voltages ESP-IDF's calibration reports, the bend above code 2880 with one own
  coefficient. No table or code copied (ESP-IDF is Apache-2.0 only).
- 2026-12-19: conversion time 5 us and 10 us from the datasheet rates.
- 2026-12-19: `EMU012` names only the channel (same text on every target); a
  warning before it names unit and GPIO.

## Rejected approaches

- eFuse calibration values for the ESP32-S3 here: changes what the boot reads,
  may move golden times (as in 063).

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

TC-047-1 to TC-047-3, see `docs/TEST_CHANGES.md`.

## Open problems

None.
