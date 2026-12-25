# 090 - ESP32: UART pins through the GPIO matrix - Eval

## Setup

`sh scripts/fetch-esp32.sh`, `sh scripts/build-qemu.sh`, `sh scripts/build-examples-esp32.sh`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release -p lohuwika-emu --test esp32 matrix -- --ignored esp32_gap_090` | passes, also the GPIO1 and GPIO3 cells with UART0 moved |
| C2 | R1 | negative | `uart` input on a pad without RX route | `P0010` with the text above |
| C3 | all | negative | the test of today's behaviour named in the requirements | fails after the fix (then removed) |

## Required tests

- `cargo test --release -p lohuwika-emu --test esp32 matrix -- --include-ignored`

## Done when

- All checks pass.
