# 075 - DMA ADC, S3 calibration, ADC2 with Wi-Fi - Eval

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `adc_continuous` at 20 kHz, two channels | codes match the engine voltages, rate within 1 % |
| C2 | R1 | negative | channel without mapped node | `EMU012`, no hang |
| C3 | R2 | positive | calibrated S3 readings over the range | within 2 LSB |
| C4 | R2 | negative | voltage above the range | end code, no wrong voltage inside the range |
| C5 | R3 | negative | ADC2 read between Wi-Fi start and stop (ESP32) | `ESP_ERR_TIMEOUT`, no `sample` |
| C6 | R3 | positive | ADC2 read after Wi-Fi stop | engine voltage |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
