# 084 - Chip matrix loader: wrong checks for large numbers - Summary

- Result: done. `matrix::load` and `matrix::parse` give `EMU090` with the
  right reason for large numbers and never panic, also in a debug build.
  Storage size product uses `checked_mul`; the ADC channel key is the pair
  (unit, channel); an integer has at most one sign.
- Merged into: `dev`
- Version impact: Z
- Last complete `PROGRESS.md`: `ad363e2`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | R1: an overflow of `entry_bytes * entries_per_page` counts as "entries do not fit" | a product beyond u32 is always larger than `sector_bytes` |
| 2026-12-25 | R2, R3: key `(unit, channel)`; touch and DAC use unit 0 | they have no unit and are compared only within their own kind |
| 2026-12-25 | R4: `strip_prefix(['-', '+'])` instead of `trim_start_matches` | strips exactly one sign; `--1` and `+-1` then fail the digit check |
| 2026-12-25 | C3 asserts that `adc = [1, 106]` on GPIO4 loads | the loader has no channel range check, so no other error applies |
| 2026-12-25 | Public API of `matrix` unchanged | ticket 080 uses the module read-only |

## Rejected approaches

- `u64` product for R1: same result, but `checked_mul` needs no cast.

## Eval checks

| # | Result |
|---|---|
| C1 | pass: `large_numbers_give_the_right_reason`, debug and release. Before: debug panic `attempt to multiply with overflow`, release accepted the file |
| C2 | pass: `loads_both_chips` |
| C3 | pass: `adc_channel_repeats_only_with_same_unit`. Before: `adc: GPIO14 repeats the channel of another GPIO (line 376)` |
| C4 | pass: `schema_errors_name_field_and_reason` (unchanged) |
| C5 | pass: `large_numbers_give_the_right_reason`. Before (storage fixed only): debug panic `attempt to multiply with overflow` at the ADC key |
| C6 | pass: `large_numbers_give_the_right_reason`. Before: `syntax: integer '--1' out of range (line 10)` |
| C7 | pass: `matrix::toml::tests::subset_parses` (`-4`, `+3`, `0`); `--1` and `+-1` in `outside_the_subset_is_refused` |

## Tests

| Command | Result |
|---|---|
| `cargo test --locked -p lohuwika-emu-bridge --test matrix` (debug) | 19 passed, 0 failed; before the fix 2 failed |
| `cargo test --release --locked -p lohuwika-emu-bridge --test matrix` | 19 passed, 0 failed; before the fix 2 failed |
| `cargo test --locked -p lohuwika-emu-bridge --lib matrix`, debug and release | 6 passed, 0 failed; before the fix 1 failed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check`, `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | pass |
| `cargo test --workspace --release --locked --no-fail-fast` on `55be92e` (`dev` merged in: 009, 068, 063, 079) | 716 passed, 0 failed, 12 ignored |

## Test changes

None. New tests and new rows in existing unit tests only.

## Open points

- The loader has no range check for ADC, touch or DAC channel numbers
  (`adc = [1, 106]` loads). Not in this ticket.
