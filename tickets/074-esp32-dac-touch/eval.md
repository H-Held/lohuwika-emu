# 074 - DAC and touch - Eval

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | firmware sets DAC code 128 on GPIO25 | engine gets VDD * 128 / 255 at that time |
| C2 | R1 | negative | DAC switched off, and DAC on the ESP32-S3 | no voltage reported |
| C3 | R2 | positive | touched and untouched value | firmware reads both |
| C4 | R2 | negative | touch channel without value set by engine or test | firmware reads the untouched value of C3, run does not hang (assumed) |

## Required tests

- One test per check, in addition to all fast tests.

## Done when

- All checks and required tests pass.
