# 073 - Wi-Fi off in a sleep - Eval

## Setup

Firmware with `esp_wifi` on `esp32s3` that connects, then sleeps; `--radio`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | deep sleep while connected | `radio`/`off` at the start of the sleep |
| C2 | R1 | negative | radio trace during the sleep | no frame of this node, no deauthentication |
| C3 | R1 | positive | after the wake-up | the firmware joins again |
| C4 | R2 | negative | light sleep while connected | no frame of this node during the sleep |
| C5 | R3 | negative | C2 without `power` | same trace |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
