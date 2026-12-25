# 087 - ESP32, ESP32-S3: an open-drain output high releases the line - Eval

## Setup

`sh scripts/fetch-esp32.sh`, `sh scripts/build-qemu.sh`, `sh scripts/build-examples-esp32.sh`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release -p lohuwika-emu --test esp32 matrix -- --ignored gap_087` | both pass: open-drain 1 with host 0 reads 0, with host 1 reads 1 |
| C2 | R2 | negative | push-pull output 1, host drives 0 | firmware reads 1 (own output), unchanged |
| C3 | all | negative | the test of today's behaviour named in the requirements | fails after the fix (then removed) |

## Required tests

- `cargo test --release -p lohuwika-emu --test esp32 matrix -- --include-ignored`

## Done when

- All checks pass.
