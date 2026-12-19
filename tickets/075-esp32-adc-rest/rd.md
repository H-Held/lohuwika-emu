# 075 - ESP32, ESP32-S3: DMA ADC, S3 calibration, ADC2 with Wi-Fi

- Status: blocked
- Difficulty: expert (I2S and GDMA paths, eFuse values, Wi-Fi shim)
- Task: none
- Requested by: emu#047
- Locked by: none
- Base: dev
- Branch: ticket/075-esp32-adc-rest
- Merge into: dev
- Needs: 047
- Related: 025 (Wi-Fi shim), 047
- Decision: none
- Version impact: Y

## Goal

emu#047 models conversions that software starts. Missing, see `docs/adc.md`
(Limits) once 047 is merged.

## Requirements

- R1: `adc_continuous` reads engine voltages on both chips.
- R2: ESP32-S3: eFuse calibration values, so that
  `adc_cali_create_scheme_curve_fitting` works; calibrated reading within 2 LSB.
  Golden times of the boot must stay, or Henry decides.
- R3: ESP32: while Wi-Fi runs, `adc_oneshot_read` on ADC2 returns
  `ESP_ERR_TIMEOUT`. The shim must take and release `adc2_wifi_acquire` in the
  same task (FreeRTOS mutex).

## Out of scope

- ULP conversions, Hall sensor, noise.
