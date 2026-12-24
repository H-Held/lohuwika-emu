# 082 - Bug: `gpio_in` example does not build - Eval

## Setup

Linux with ESP-IDF: `sh scripts/fetch-esp32.sh`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `sh scripts/build-examples-esp32.sh` | exit 0, `downloads/examples/esp32/gpio_in.bin` and `downloads/examples/esp32s3/gpio_in.bin` exist |
| C2 | R1 | negative | same script on `dev` before the fix | `BUILD001: gpio_in does not build`; decisive line of the build log is in `SUMMARY.md` |
| C3 | R1 | negative | `grep -c lohuwika_ble` in both `build-gpio_in/build.ninja` after C1 | 0 in both |
| C4 | R2 | negative | syntax error in `gpio_in/main/main.c`, script again | exit 1, compiler error line and then `BUILD001: gpio_in does not build` on standard error |
| C5 | R2 | positive | CI run of the ticket branch | job "Emulators" green, no `BUILD001` |

## Required tests

- All tests of the CI job "Emulators" and all fast tests.

## Done when

- All checks pass. CI on `dev` is green after the merge, run link in `SUMMARY.md`.
