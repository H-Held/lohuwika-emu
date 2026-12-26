# 104 - Progress

Updated: 2026-12-26 05:35 UTC

## State

Race reproduced and fixed in `stm32.rs` and `rtl.rs`. Next: full run, merge.

## Next step

Full run under the shared lock, then merge into `dev`.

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

| after the fix, `-- copy_starts_while`, 20 times each for `stm32`, `rtl`, `avr` (load about 12) | 20 x `test result: ok. 1 passed; 0 failed` each |
| `--test stm32 -- platform_files_next_to_the_program copy_starts` | `test result: ok. 2 passed; 0 failed` |
| `--test rtl -- package_builds_blink copy_starts` | `test result: ok. 2 passed; 0 failed` |
| `--test avr` | `test result: ok. 49 passed; 0 failed` |
| fmt, clippy `-D warnings` (Linux and `x86_64-pc-windows-gnu` for `lohuwika-emu`), deny, hygiene | clean |

## Test changes

None.

## Open problems

- Outside this ticket: `cli/tests/package.rs` (`stubs`) writes stand-in
  tool scripts with `fs::write` that the package script later runs. Same
  race in principle; the run comes much later than any fork, so very
  unlikely. Not changed.
