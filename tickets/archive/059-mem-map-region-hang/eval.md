# 059 - `mem`: link map region outside the chip windows hangs - Eval

## Setup

`cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `usage` / `mem --map` with regions `a 0x3FC88000 0x1000`, `b 0x30000000 0xFC89000` (esp32s3) | ends within 1 s; result or `EMU044` text as decided; test fails on base (timeout) |
| C2 | R2 | positive | existing layout tests and `mem` tests, map with a zero size reservation at a region end | same report as on base |
| C3 | R3 | negative | map with origin `0xffffffffffffff00` and length `0x1000` | `EMU044` or correct report, no panic (debug and release) |

## Required tests

- `mem::layout` unit tests, `cli/tests/esp32/mem.rs` fast tests.

## Done when

- All checks and required tests pass.
