# 084 - Progress

Updated: 2026-12-25 02:00 UTC

## State

R1 to R4 fixed with tests. Affected tests green in debug and release.

## Next step

Full run and merge (hold.sh procedure).

## Decisions and assumptions

- 2026-12-25: R1 uses `checked_mul`; an overflow counts as "does not fit".
- 2026-12-25: R2 and R3: the channel key is the pair (unit, channel). Touch
  and DAC use unit 0, compared only within their own kind.
- 2026-12-25: R4: at most one sign before the digits (`strip_prefix`).
- 2026-12-25: C3 asserts that `adc = [1, 106]` on GPIO4 loads: the loader
  has no channel range check, so no other error applies.

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|
| before fix, `cargo test --locked -p lohuwika-emu-bridge --test matrix` (debug) | 2 failed: `attempt to multiply with overflow` at the storage check; `GPIO14 repeats the channel of another GPIO` |
| same, after storage fix only | panic `attempt to multiply with overflow` at the ADC key (C5) |
| same, after ADC fix only | `syntax: integer '--1' out of range (line 10)` (C6) |
| before fix, `--release --test matrix` | storage file accepted (`unwrap_err` on `Ok`); GPIO14 repeat |
| before fix, `--lib matrix` | `a = --1` gave `integer '--1' out of range` |
| after fix, `--test matrix`, debug and release | `test result: ok. 19 passed; 0 failed` |
| after fix, `--lib matrix`, debug and release | `test result: ok. 6 passed; 0 failed` |

## Test changes

None.

## Open problems
