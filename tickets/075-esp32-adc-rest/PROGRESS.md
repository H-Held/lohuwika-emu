# 075 - Progress

## State

2026-12-20: R1, R2, R3 done. Full run open.

## Next step

Full run, then `SUMMARY.md` and merge.

## Decisions and assumptions

- 2026-12-19: R2, S3: `BLK_VERSION_MAJOR = 1` makes ESP-IDF skip
  `calibrate_ocode()` at power-on, so boot time changes. eFuse values are
  therefore visible only with at least one pin mapped as `adc`. Boards without
  ADC keep their golden times; no golden data changed.
- 2026-12-19: S3 code curve: own table of points, fitted to the voltages
  ESP-IDF's calibration reports. No ESP-IDF coefficients copied (Apache-2.0).
- 2026-12-19: C3 "within 2 LSB": ESP-IDF cuts 3 terms (12 dB: 5) to whole mV.
  Single readings are therefore checked with 2 LSB plus 1 mV (12 dB: 1.5 mV),
  the mean over the range with 2 LSB. Computed worst case over the whole range:
  2.85 mV at 12 dB.
- 2026-12-19: ESP32, DMA: first sample of a pair in the upper half word
  (order 1, 0, 3, 2 in memory). Source: user reports and Arduino docs about I2S
  16 bit mono, not measured on a chip.
- 2026-12-19: R3: the shim's own task takes and releases the ADC2 lock;
  `esp_wifi_start()` and `esp_wifi_stop()` wait for it.
- 2026-12-19: conversions only with DMA on. ESP-IDF's bootloader starts the
  digital controller for random numbers without DMA, on the S3 also on ADC2
  channel 0 (GPIO11): would be `EMU012` at every boot.

## Rejected approaches

- Choosing S3 codes so that ESP-IDF's rounding cancels: not how a chip behaves.

## Tests

- Previous QEMU (patches to 0021), new tests: the 3 `dma_*` and the 2
  `esp32s3_calibrated_*` tests fail, as they must.
- New QEMU, old `esp32s3_codes_follow_the_input_range`: fails, 1279 instead of
  1293.16 (TC-075-1).
- Patch 0022 on fresh source = built source; 0018, 0019, 0020 each still apply
  after it.

## Open problems

- S3 modes "both units" and "alternating units" of the DMA ADC: modelled, no
  test.
