# 078 - Chip matrix file - Eval

## Setup

```sh
cargo build --release --locked
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release -p lohuwika-emu-bridge --test matrix loads_both_chips` | both files load, GPIO count `esp32` 34, `esp32s3` 45 (or datasheet value named in file) |
| C2 | R1 | negative | `... matrix missing_pin_refused` | GPIO 20 of `esp32` absent, serve refuses it with `P0002` |
| C3 | R2 | positive | `... matrix every_entry_has_source` | pass |
| C4 | R2 | negative | `... matrix entry_without_source_rejected` (temp copy) | `EMU090`, `matrix <file>: source: missing` |
| C5 | R3 | positive | load valid file | no error |
| C6 | R3 | negative | `... matrix unknown_function_rejected` | `EMU090`, `matrix <file>: function: unknown <name>` |
| C7 | R4 | positive | `... matrix agrees_with_045_table` | pass |
| C8 | R4 | negative | `... matrix_detects_table_difference` | one removed function in temp copy fails with pin and function named |
| C9 | R5 | positive | read docs | rule and format present |
| C10 | R5 | negative | hygiene link check with broken link in temp copy | fails |

## Required tests

- All fast tests.

## Done when

- All checks pass.
