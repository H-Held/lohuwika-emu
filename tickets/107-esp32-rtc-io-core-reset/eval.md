# 107 - RTC IO settings survive a core reset - Eval

## Setup

`sh scripts/build-qemu.sh`, `sh scripts/build-examples-esp32.sh`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `esp32` firmware sets DAC code 128 on GPIO25, then a timer watchdog core reset | no `analog` with `on` `false` at the reset; fails before the fix |
| C2 | R2 | positive | both chips: pull-up of an RTC pad, then a core reset | the pad still reads high before the firmware changes it |
| C3 | R3 | negative | DAC on, then `EN` low | `analog` with `on` `false` at the time of `EN` low |
| C4 | R3 | negative | pull-up set, then `EN` low and high | the pad has no pull |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
