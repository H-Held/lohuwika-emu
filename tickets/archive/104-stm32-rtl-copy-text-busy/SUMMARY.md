# 104 - Summary

Merged: 2026-12-26 into `dev`. Version impact: none (CHANGELOG entry Z,
tests only, as 103).

## Result

`cli/tests/stm32.rs` and `cli/tests/rtl.rs` no longer write the program
they start with `std::fs::copy`. Each has `program_copy(folder)`, used by
`platform_files_next_to_the_program_or_from_the_env_folder` and
`package_builds_blink_from_another_directory`. It calls
`common::copy_program`: on Linux `cp` writes the copy, so no write
descriptor of the test process points at it (cause: see 103). The helper
and the stress loop of 103 moved to `cli/tests/common/mod.rs`
(`copy_program`, `copies_start_while_other_threads_spawn`); `avr.rs` uses
them too. New stress tests `program_copy_starts_while_other_threads_spawn`
in `stm32.rs` and in `rtl.rs` (module `linux`).

## Decisions

- 2026-12-26: each file gets `program_copy`, used by the real test and by
  its stress test, so the stress test checks exactly that setup step.
- 2026-12-26: stress tests outside `speed_medium`: they take below 2 s
  (fast class).
- 2026-12-26: not a test change under `docs/TEST_CHANGES.md`: no
  expectation, limit, golden file or skip changed (as 103). No `TC` entry.
- 2026-12-26: `PathBuf` in the signature of the Linux-only stress helper is
  written out (`std::path::PathBuf`): an import would be unused on Windows.

## Rejected approaches

- See 103 (rename, retry, hard link).

## Tests

- Before the fix (commit `f717ae1`): `cargo test --release --locked -p
  lohuwika-emu --test stm32 -- copy_starts_while`: `test result: FAILED. 0
  passed; 1 failed`, 8 of 50 `Text file busy`; same with `--test rtl`:
  `FAILED. 0 passed; 1 failed`, 8 of 50.
- After the fix, `-- copy_starts_while` 20 times each for `stm32`, `rtl`,
  `avr` at load about 12: 20 x `test result: ok. 1 passed; 0 failed` each.
- `--test stm32 -- platform_files_next_to_the_program copy_starts`:
  `ok. 2 passed`; `--test rtl -- package_builds_blink copy_starts`:
  `ok. 2 passed`; `--test avr`: `ok. 49 passed; 0 failed`.
- fmt, clippy `-D warnings` (also `-p lohuwika-emu --target
  x86_64-pc-windows-gnu`), `cargo deny check`, hygiene: clean.
- Full run `cargo test --workspace --release --locked --no-fail-fast` on
  `ce82b6c` (= `dev` `baad7f4` + this ticket): exit 0, 41 test binaries,
  820 passed, 0 failed, 8 ignored.

## Test changes

None.

## Open points

- `cli/tests/package.rs` (`stubs`) writes stand-in tool scripts with
  `fs::write` that the package script runs later. Same race in principle;
  the run comes long after the write, so very unlikely. Not changed.

Last complete `PROGRESS.md`: commit `ce82b6c`.
