# 047 - Summary

Merged: 2026-12-19 into `dev`. Version impact: Y.

## Result

- `esp32`, `esp32s3`: every pin of ADC1 and ADC2 offers `adc`, the endpoint
  offers `sample` (R1). One-shot conversions read the node voltage of the
  engine. Model, accuracy, limits: `docs/adc.md`.
- QEMU patch `0021` (model `lohuwika_esp32_sens.c`), hook `lohuwika_emu_sample`
  (ABI 1 stays), example `examples/esp32-adc`.
- Pin without mapped node: `EMU012` (before: the firmware hung).
- QEMU must be built again: `sh scripts/build-qemu.sh`.

## Decisions

- 2026-12-19: DAC and touch not here: no protocol message, R1 asks only for
  `adc`. Ticket 074.
- 2026-12-19: DMA conversions, S3 calibration, ADC2 lock with Wi-Fi: ticket 075.
- 2026-12-19: the model is a new file inside the patch: `scripts/build-qemu.sh`
  belongs to locked ticket 018.
- 2026-12-19: ESP32 curve fitted to the voltages ESP-IDF's calibration reports;
  no code or table copied (ESP-IDF is Apache-2.0 only).
- 2026-12-19: conversion time 5 us (ESP32), 10 us (ESP32-S3): datasheet rates.
- 2026-12-19: `EMU012` keeps the text of every target; a warning before it names
  unit, channel and GPIO.
- 2026-12-19: this ticket had no `eval.md`; checks are the tests below.

## Rejected approaches

- eFuse calibration values for the ESP32-S3 here: changes what the boot reads,
  may move golden times.

## Tests

Linux, QEMU with patches 0001 to 0017 and 0021. fmt, clippy, deny: ok.

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` on 8f9e4e3 | 595 passed, 0 failed, 7 ignored |

- Positive: `adc_channels_offer_adc`, `esp32_calibrated_readings_are_the_engine_voltage`,
  `esp32_bends_above_2450_mv_like_the_chip`, `esp32s3_codes_follow_the_input_range`,
  `width_and_conversion_time_follow_the_chip`, `samples_do_not_depend_on_the_step_size`,
  `sample_waits_for_the_value_of_the_engine`.
- Negative: `no_pin_offers_a_mode_the_chip_cannot_have`, `adc_on_another_pin_is_p0010`,
  `channel_without_node_is_emu012`, `voltages_outside_the_range_give_the_end_codes`,
  `sample_without_node_or_value_is_an_error`.

## Test changes

TC-047-1 to TC-047-3: `docs/TEST_CHANGES.md`.

## Open points

- Not run here: Windows, macOS.
- `0021` applies alone and after `0018`, `0019`, `0020`. `0020` (063) does not
  apply after `0018` (053): one hunk, noted in 063.

## Last complete PROGRESS.md

2c32b9c
