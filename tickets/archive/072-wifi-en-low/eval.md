# 072 - EN low turns the Wi-Fi off - Eval

## Setup

`examples/esp32s3-wifi-http/` with `--radio`, engine with capability `power`,
pin `EN` mapped as `in`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `EN` low while the station is started | `radio`/`off` at the time of the edge |
| C2 | R1 | negative | 500 ms after `EN` low | no frame of this node in the radio trace, no `radio` message |
| C3 | R2 | negative | connected station, `EN` low | no deauthentication frame in the trace |
| C4 | R3 | positive | `EN` high again | the firmware joins and gets an address |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
