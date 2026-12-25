# 086 - ESP32, ESP32-S3: internal pull-up of the pads - Eval

## Setup

`sh scripts/fetch-esp32.sh`, `sh scripts/build-qemu.sh`, `sh scripts/build-examples-esp32.sh`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release -p lohuwika-emu --test esp32 matrix -- --ignored gap_086` | both tests pass |
| C2 | R1 | negative | same, pin driven to 0 by the host with the pull-up on | firmware reads 0 (part of the test) |
| C3 | R3 | positive | `cargo test --release -p lohuwika-emu --test esp32 matrix` | no `gap emu#086` ignore left; count line has the cells as pass |
| C4 | all | negative | the test of today's behaviour named in the requirements | fails after the fix (then removed) |

## Required tests

- `cargo test --release -p lohuwika-emu --test esp32 matrix -- --include-ignored`

## Done when

- All checks pass.
