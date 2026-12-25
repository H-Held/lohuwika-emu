# 070 - AVR edge mode PWM faults - Eval

## Setup

`sh scripts/fetch-avr.sh && sh scripts/build-examples-avr.sh` (Linux or WSL).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cli/tests/avr/pwm_duty.c`, `pwm` not agreed | after the change to 255 the last edge is a rise, none after it |
| C2 | R2, R3 | positive | one firmware per mode, `pwm` not agreed | period and high time as the datasheet formula, exact to 1 cycle |
| C3 | R4 | negative | write `PORTB` while Timer1 drives `PB1` | no edge on `PB1` |
| C4 | R5 | positive | every mode with and without `pwm` | rebuilt edges identical |
| C5 | R5 | negative | `high_ps` off by 1 tick in a copy | C4 comparison fails |

## Required tests

- all, including `speed_medium`.

## Done when

- All checks pass on Linux.
