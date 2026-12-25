# 056 - Progress

Updated: 2026-12-25 03:15 UTC

## State

Docs done: subsection `Instruction timing: error bounds` in
`docs/esp32-validation-runtime.md`, G8 row, `docs/esp32-validation.md` row,
CHANGELOG. C1 to C4 pass.

## Next step

Merge `dev`, checks, full run, merge.

## Decisions and assumptions

- 2026-12-21: Henry, decision A: error bounds only.
- 2026-12-25: documented emulator loop times are 805 us (`esp32`) and 800 us
  (`esp32s3`), not 808 us as in R1. Reason: C2 needs +/- 2 us of the
  measurement; 3 runs gave the same values. 808 us was the 2026-12-13 value.
  The table row of section 5 got the new values too.

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|
| C2 `T integer_wrap_float_double_and_instruction_time -- --nocapture` | 1 passed; esp32 loop_us 805, esp32s3 800 |
| C2 compare script, documented values | ok; with 808 for esp32s3: FAIL (negative) |
| C3 `T gap_instruction_timing_is_cycle_accurate` | 0 passed; 1 ignored |
| C4 `git diff --exit-code origin/dev...HEAD -- qemu bridge cli/tests` | exit 0 |
| Link check (relative links, anchors) of the changed docs | ok; broken anchor and file in a copy found (negative) |

## Test changes

None.

## Open problems
