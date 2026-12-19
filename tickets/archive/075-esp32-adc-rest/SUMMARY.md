# 075 - Summary

Merged: 2026-12-20 into `dev`. Version impact: Y.

## Result

- R1: `adc_continuous` reads engine voltages on `esp32` (I2S0) and `esp32s3`
  (GDMA). QEMU patch `0022`, new model `lohuwika_esp32_adc_dma.c`.
- R2: `esp32s3` has ADC calibration values in the eFuses when a pin is mapped as
  `adc`; `adc_cali_create_scheme_curve_fitting` works.
- R3: `esp32`: ADC2 returns `ESP_ERR_TIMEOUT` from `esp_wifi_start()` to
  `esp_wifi_stop()` (`esp_wifi` shim).
- Hook `lohuwika_emu_adc_pins` (ABI 1 stays). Examples `esp32-adc-dma`,
  `esp32-adc-wifi`. Model and limits: `docs/adc.md`.
- QEMU must be built again: `sh scripts/build-qemu.sh`.

## Decisions

- 2026-12-19: eFuse values only with an `adc` pin: they make ESP-IDF skip its
  OCode calibration, which shortens the boot. Boards without ADC keep their
  golden times, no golden data changed.
- 2026-12-19: S3 curve is an own table, no ESP-IDF coefficients copied
  (Apache-2.0).
- 2026-12-19: C3 "within 2 LSB": ESP-IDF cuts 3 terms (12 dB: 5) to whole mV.
  Single readings checked with 2 LSB plus 1 mV (12 dB: 1.5 mV), the mean over
  the range with 2 LSB. Computed worst case: 2.85 mV at 12 dB.
- 2026-12-19: conversions only with DMA on; the bootloader's random number setup
  would otherwise end every S3 boot with `EMU012` (GPIO11).
- 2026-12-19: `esp32`: the two results of a word are swapped. Source: user
  reports and Arduino docs about I2S 16 bit mono, not measured on a chip.
- 2026-12-19: the shim's task takes and releases the ADC2 lock (mutex).

## Rejected approaches

- S3 codes chosen so that ESP-IDF's rounding cancels: not how a chip behaves.

## Tests

Linux, QEMU with patches 0001 to 0017, 0021, 0022. fmt, clippy, deny: ok.

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` on 88c5bb9 | 601 passed, 0 failed, 7 ignored |

- C1: `dma_codes_and_rate_follow_the_engine`, `dma_loses_and_repeats_no_result`.
- C2: `dma_channel_without_node_is_emu012`.
- C3: `esp32s3_calibrated_readings_are_the_engine_voltage`.
- C4: `esp32s3_calibrated_readings_stop_at_the_range`,
  `voltages_outside_the_range_give_the_end_codes`.
- C5, C6: `esp32_adc2_is_taken_while_wifi_runs`.
- Hook: `model_sees_which_pins_are_adc_pins`.
- Previous QEMU: the three `dma_*` and two `esp32s3_calibrated_*` tests fail.

## Test changes

TC-075-1: `docs/TEST_CHANGES.md`.

## Open points

- Not run here: Windows, macOS.
- S3 modes "both units" and "alternating units" of the DMA ADC: modelled, no test.
- `0018`, `0019`, `0020` each apply before 0021 and 0022.

## Last complete PROGRESS.md

`tickets/075-esp32-adc-rest/PROGRESS.md` at d4d8c8c.
