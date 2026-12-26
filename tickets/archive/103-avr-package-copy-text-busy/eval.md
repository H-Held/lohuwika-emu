# 103 - AVR package tests: "Text file busy" - Eval

## Setup

`cargo test --release --locked -p lohuwika-emu --test avr`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | 20 runs of `--test avr` in a row while another build runs | no `Text file busy`, all pass |
| C2 | R2 | negative | break the package lookup on purpose (local change only) | both tests fail with their assertion text |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test avr`

## Done when

- All checks and required tests pass.
