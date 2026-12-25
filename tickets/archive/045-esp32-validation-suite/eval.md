# 045 - ESP32 and ESP32-S3 validation suite - Eval

## Setup

```sh
sh scripts/fetch-esp32.sh && sh scripts/build-examples-esp32.sh
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release --locked -p lohuwika-emu-bridge --lib reference` | 17 passed, 4 ignored |
| C2 | R5 | negative | same with `-- --ignored` | the 4 gap tests fail with their assertion |
| C3 | R2, R3 | both | `cargo test --release --locked -p lohuwika-emu --test esp32 validation_pins` | all pass |
| C4 | R4 | both | `cargo test --release --locked -p lohuwika-emu --test esp32 validation_runtime` | all pass, gaps ignored |

## Required tests

- all

## Done when

- All checks and required tests pass.
