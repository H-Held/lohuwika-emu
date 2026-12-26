# 103 - Progress

Updated: 2026-12-26 03:55 UTC

## State

Cause proven, fix done, C1 and C2 checked. Next: merge `dev`, full run, merge.

## Next step

Full run under the shared lock, then merge into `dev`.

## Decisions and assumptions

- 2026-12-26: cause proven, no longer assumed. A write descriptor of the
  test process is inherited by every child that another test thread forks
  (until its `exec`; `O_CLOEXEC` closes it only there). `execve` of the copy
  in that window fails with `ETXTBSY`. Stress test before the fix: 14 of 50
  starts failed with `Text file busy` (os error 26).
- 2026-12-26: fix: on Linux `cp` writes the copy (new helper `copy_program`),
  so no descriptor of the test process ever points at it. Deterministic, no
  retry. Other systems keep `std::fs::copy` (no `ETXTBSY` on exec there).
- 2026-12-26: the bridge copy of `package_runs_blink_from_another_directory`
  uses the same helper: the product (`serve`) starts that copy, so the same
  race could make `serve` fail there.
- 2026-12-26: not a test change in the sense of `docs/TEST_CHANGES.md`: no
  expectation, limit, golden file or skip changed; only the way the test
  setup writes the program copy. No `TC` entry.
- 2026-12-26: product code is not affected: it writes no program that it then
  starts itself (checked `bridge/src`, `cli/src`: written files are traces,
  ROMs, logs, headers; RTL programs are written by `make` in a child).

## Rejected approaches

- Temp name and rename: still 8 of 50 starts failed. `ETXTBSY` counts open
  writers per file (inode), and rename keeps the inode.
- Retry on `ETXTBSY`: allowed by the ticket, but it only hides the window.
- Hard link instead of copy: fails across file systems (`EXDEV`, for example
  a tmpfs temp folder).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test avr -- package_copy_starts`, before the fix | `test result: FAILED. 0 passed; 1 failed` (14 of 50 `Text file busy`) |
| same, after the fix, 20 times | 20 x `test result: ok. 1 passed; 0 failed` |
| C1: `cargo test --release --locked -p lohuwika-emu --test avr`, 20 times, load about 7 | 20 x `test result: ok. 49 passed; 0 failed` |
| C2: `paths::resolve` returns the `downloads/` path (local change only), `-- package_ list_targets_names` | `test result: FAILED. 1 passed; 3 failed`: assertions at `avr.rs` 331, 362 and `package serve did not start` |
| fmt, clippy `-D warnings`, deny, hygiene | clean; hygiene `16 passed`, `3 passed`, `4 passed`, `1 passed` |

## Test changes

None (see decisions).

## Open problems

- Same race outside this ticket: `cli/tests/stm32.rs` (`std::fs::copy` of
  the program, line 680) and `cli/tests/rtl.rs` (line 364).
