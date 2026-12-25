# 089 - ESP32, ESP32-S3: SPI2 master transfers and signals on the pins - Eval

## Setup

`sh scripts/fetch-esp32.sh`, `sh scripts/build-qemu.sh`, `sh scripts/build-examples-esp32.sh`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release -p lohuwika-emu --test esp32 matrix -- --ignored gap_089` | both pass |
| C2 | R2 | negative | host drives MISO 0 | firmware reads `00`, not `ff` |
| C3 | all | negative | the test of today's behaviour named in the requirements | fails after the fix (then removed) |

## Required tests

- `cargo test --release -p lohuwika-emu --test esp32 matrix -- --include-ignored`

## Done when

- All checks pass.
