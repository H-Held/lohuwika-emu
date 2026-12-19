# 062 - ESP32-S3 demo firmware: delivered ELF cannot be started - Eval

## Setup

`cargo build --release --locked`. QEMU and demo as in `examples/README.md`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `serve --target esp32s3 --firmware <ELF>` | exit 1, EMU018, text names ELF and the flash image |
| C2 | R1 | negative | same with `--target esp32` | as C1 |
| C3 | R2 | negative | `--firmware missing.bin` | exit 1, EMU018, text with the system error |
| C4 | R1 | negative | random bytes as firmware | EMU018, old text |
| C5 | R1 | positive | `serve --target esp32s3 --firmware demo.bin` | starts, `hello` |
| C6 | R3 | positive | list the package of 018 | `esp32s3-demo.bin` in it, starts |
| C7 | R4 | positive | read `examples/README.md` | names the file to start |

## Required tests

- Unit tests for C1 to C4, in addition to all fast tests.

## Done when

- All checks and required tests pass. C6 may move to 018.
