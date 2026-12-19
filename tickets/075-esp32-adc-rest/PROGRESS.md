# 075 - Progress

## State

2026-12-19: design done, no code yet.

## Next step

Patch `0022-esp32-adc-dma.patch`, then eFuse values, then the Wi-Fi shim.

## Decisions and assumptions

- 2026-12-19: R2, S3: `BLK_VERSION_MAJOR = 1` makes ESP-IDF skip
  `calibrate_ocode()` at power-on, so boot time changes. eFuse values are
  therefore visible only with at least one pin mapped as `adc`. Boards without
  ADC keep their golden times; no golden data changed.
- 2026-12-19: S3 code curve: own table of points, no ESP-IDF coefficients
  copied (Apache-2.0).
- 2026-12-19: ESP32, DMA: first sample of a pair in the upper half word
  (order 1, 0, 3, 2 in memory), known behaviour of I2S 16 bit mono.
- 2026-12-19: R3: the shim's own task takes and releases the ADC2 lock;
  `esp_wifi_start()` and `esp_wifi_stop()` wait for it.

## Tests

None yet.
