# 068 - fetch-verilator.sh: build fails with flex 2.7.20 (yyread defined twice) - Eval

## Setup

Delete `downloads/verilator/install`, then `sh scripts/fetch-verilator.sh`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | build with flex 2.7.20 | exit 0, `verilator --version` runs; base: `FETCH005` |
| C2 | R2 | positive | build on the CI image (flex 2.6.4) | exit 0 |
| C3 | R1 | negative | fake `flex` in `PATH` whose output lacks `yyread`, header declares it | patch is added to `V3ParseLex.cpp` |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test rtl`

## Done when

- All checks and required tests pass.
