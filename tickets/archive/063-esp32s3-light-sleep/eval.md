# 063 - ESP32-S3: light sleep and deep sleep - Eval

## Setup

Example firmware with timer and GPIO wake-up, built as in `examples/`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R3 | positive | light sleep 50 ms with timer wake-up | `power` `light_sleep` at the call, `active` 50 ms later (within 1 %), UART text after the call |
| C2 | R2 | positive | light sleep, `edge` 1 on the wake-up pin after 10 ms | `active` at 10 ms |
| C3 | R4 | positive | deep sleep 100 ms | `deep_sleep`, restart, wake-up cause timer, RTC variable kept |
| C4 | R5 | positive | 1 s light sleep | wall time at most that of 1 s idle |
| C5 | - | negative | engine without `power` | same UART text, no `power` message |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
