# 056 - Instruction timing: documented error bounds - Eval

## Setup

As for 053 (`docs/TESTING.md`), with 053 on `dev`:

```sh
sh scripts/fetch-esp32.sh
sh scripts/build-qemu.sh
sh scripts/build-examples-esp32.sh
```

`T` = `cargo test --release --locked -p lohuwika-emu --test esp32`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `grep -n -A20 "Instruction timing: error bounds" docs/esp32-validation-runtime.md` | every item of R1 with its number is there |
| C2 | R1 | negative | `T integer_wrap_float_double_and_instruction_time -- --nocapture`, compare `loop_us` of both chips with the subsection | documented emulator value within +/- 2 us of the measured one; a different documented value fails |
| C3 | R2 | positive | `T gap_instruction_timing_is_cycle_accurate` | 0 passed, 1 ignored |
| C4 | R2 | negative | `git diff --exit-code origin/dev...HEAD -- qemu bridge cli/tests` | exit 0: no code, test or golden change |

## Required tests

- `integer_wrap_float_double_and_instruction_time`, and all fast tests.

## Done when

- All checks and required tests pass.
