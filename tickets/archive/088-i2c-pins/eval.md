# 088 - ESP32, ESP32-S3: I2C master signals on the GPIO matrix pins - Eval

## Setup

`sh scripts/fetch-esp32.sh`, `sh scripts/build-qemu.sh`, `sh scripts/build-examples-esp32.sh`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release -p lohuwika-emu --test esp32 matrix -- --ignored gap_088` | both pass |
| C2 | R1 | negative | probe with no device | answer starts with `ok`, within the 2 s cell limit |
| C3 | all | negative | the test of today's behaviour named in the requirements | fails after the fix (then removed) |

## Required tests

- `cargo test --release -p lohuwika-emu --test esp32 matrix -- --include-ignored`

## Done when

- All checks pass.
