# 064 - ESP32 and ESP32-S3: radio states - Eval

## Setup

`examples/esp32s3-wifi-http/` with `--radio`, engine with capability `power`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | one UDP packet of 100 bytes at 1 Mbps | `tx` for its air time (within 1 %), then `rx` |
| C2 | R2 | positive | start and stop of the station | `off`, `rx` after `esp_wifi_start`, `off` after `esp_wifi_stop` |
| C3 | R3 | negative | same firmware without `--radio` | no `radio` message |
| C4 | R4 | negative | power tests of 028 | pass, unchanged |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
