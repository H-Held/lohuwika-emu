# 103 - Summary

Merged: 2026-12-26 into `dev`. Version impact: none (CHANGELOG entry Z,
tests only, as the cleanups).

## Result

The `ETXTBSY` ("Text file busy") failures of the AVR package tests are
fixed. Cause proven: a write descriptor of the test process is inherited by
every child that another test thread forks, until that child calls `exec`.
`execve` of the program copy in that window fails with `ETXTBSY`. Fix in
`cli/tests/avr.rs`: new helper `copy_program`; on Linux `cp` writes the
copy, so the test process never holds it open. Used by `package_copy`
(both failing tests and `package_runs_blink_from_another_directory`) and for
the bridge copy of that test. Other systems keep `std::fs::copy`. No retry.
New stress test `package_copy_starts_while_other_threads_spawn`.

## Decisions

- 2026-12-26: `cp` in a child instead of a retry: deterministic, the window
  is gone instead of hidden.
- 2026-12-26: bridge copy with the same helper: `serve` starts that copy,
  so the same race could make `serve` fail.
- 2026-12-26: not a test change in the sense of `docs/TEST_CHANGES.md`: no
  expectation, limit, golden file or skip changed, only how the setup
  writes the copy. No `TC` entry.
- 2026-12-26: product not affected: `bridge/src`, `cli/src` start no program
  that they write themselves (traces, ROMs, logs, headers; RTL programs are
  written by `make` in a child).
- 2026-12-26: CHANGELOG impact `(Z)` for "none", as the cleanup entries.

## Rejected approaches

- Temp name and rename: still 8 of 50 starts failed. `ETXTBSY` counts open
  writers per file (inode); rename keeps the inode.
- Retry on `ETXTBSY` (allowed by the ticket): hides the window only.
- Hard link: fails across file systems (`EXDEV`, tmpfs temp folder).

## Tests

- Stress test before the fix (commit `7b22c60`): `cargo test --release
  --locked -p lohuwika-emu --test avr -- package_copy_starts`:
  `test result: FAILED. 0 passed; 1 failed`, 14 of 50 `Text file busy`.
- Same after the fix, 20 times: 20 x `test result: ok. 1 passed; 0 failed`.
- C1 (positive): `cargo test --release --locked -p lohuwika-emu --test avr`,
  20 times at load about 7: 20 x `test result: ok. 49 passed; 0 failed`.
- C2 (negative): `paths::resolve` returns the `downloads/` path (local
  change only): `test result: FAILED. 1 passed; 3 failed`; the two tests
  fail at their assertions (` not built` / ` needs perl, make, g++`), the
  blink test with `package serve did not start`.
- fmt, clippy `-D warnings`, `cargo deny check`, hygiene: clean.
- Full run `cargo test --workspace --release --locked --no-fail-fast` on
  `1b4b675` (= `dev` `8206197` + this ticket): exit 0, 41 test binaries,
  818 passed, 0 failed, 8 ignored.

## Test changes

None.

## Open points

- Same race outside this ticket: `cli/tests/stm32.rs` (copy of the program
  before `spawn_blink`) and `cli/tests/rtl.rs` (copy into `pkg/`) use
  `std::fs::copy` and then start the copy. Not seen failing yet.

Last complete `PROGRESS.md`: commit `1b4b675`.
