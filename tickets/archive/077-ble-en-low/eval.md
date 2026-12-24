# 077 - EN low during a Bluetooth LE frame - Eval

## Setup

Library level, as `bridge/tests/ble.rs`: one node that advertises every 100 ms.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `power_off` 50 us after the start of an advertising frame | `radio`/`off` at exactly this time; fails before the fix |
| C2 | R2 | negative | 500 ms after `power_off` | no further frame of this node in the radio trace, no radio state |
| C3 | R2 | negative | `power_off` between two advertising events | one `off` at most, no `tx` after it |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
