# 061 - Runtime memory report: cut over-long line is read as a report - Eval

## Setup

`cargo test --release --locked -p lohuwika-emu-bridge --lib mem::runtime`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | feed a prefix without newline, then a valid report line ending `main_stack_min=2500` and a newline; prefix length chosen so that byte 512 falls after `main_stack_min=25` | no report (`heap: not reported ...`); fails on base (reports `25`) |
| C2 | R2 | positive | feed a valid report line of 511 bytes (padded with log prefix) | values as in the line |
| C3 | R1 | positive | over-long line, then a valid line | the valid line is first and last |

## Required tests

- `mem::runtime` unit tests, all fast tests.

## Done when

- All checks and required tests pass.
