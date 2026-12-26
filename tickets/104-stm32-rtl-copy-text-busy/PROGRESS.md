# 104 - Progress

Updated: 2026-12-26 05:20 UTC

## State

Race reproduced in `stm32.rs` and `rtl.rs` with stress tests; fix next.

## Next step

`program_copy` of both files uses `common::copy_program`.

## Decisions and assumptions

- 2026-12-26: `copy_program` of 103 and its stress loop moved to
  `cli/tests/common/mod.rs` (`copies_start_while_other_threads_spawn`),
  used by `avr.rs`, `stm32.rs`, `rtl.rs`.
- 2026-12-26: each file gets `program_copy(folder)`, used by the real test
  and by its stress test, so the stress test checks the same setup step.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test stm32 -- copy_starts_while`, before the fix | `test result: FAILED. 0 passed; 1 failed` (8 of 50 `Text file busy`) |
| same with `--test rtl`, before the fix | `test result: FAILED. 0 passed; 1 failed` (8 of 50 `Text file busy`) |

## Test changes

None.

## Open problems
