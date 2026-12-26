# 099 - Summary

Merged: 2026-12-26 into `dev`. Version impact: none (CHANGELOG entry Z, as
cleanups 029 to 065: no user-visible change).

## Result

Review of 090, 098, 097, 018, 043. Findings with file, kind and result:
[docs/reviews/2026-12-26-099-cleanup.md](../../../docs/reviews/2026-12-26-099-cleanup.md).
48 findings: 11 fixed (F1, F2 `bridge/src/rom.rs`, `error.rs`; F3 to F6
package and esp32 tests with the new `cli/tests/common/package.rs`; F7
`docs/PACKAGE.md`; F8 to F10 `i2c_wire.rs`, `matrix.rs`; F11 changelog),
3 bugs in new tickets, 34 kept with reason. No behaviour change.

New bug tickets: [101](../../101-package-ps1-python-probe/rd.md) (Python
probe of `package.ps1` under Windows PowerShell 5.1),
[102](../../102-package-ps1-x64-check/rd.md) (x86_64 check passes on
ARM64), [103](../../103-avr-package-copy-text-busy/rd.md) (`ETXTBSY` race
of two AVR package tests).

## Decisions

- 2026-12-26: no ticket besides 099 locked on `dev`: no file skipped (R5).
- 2026-12-26: `git diff --stat 40e3123 origin/dev -- qemu/ bridge/include/
  scripts/build-qemu.sh` not empty (`qemu/README.md` one line,
  `scripts/build-qemu.sh` of 018: Windows cross build, fewer configure
  features). No patch, hook or header changed: full run with the shared
  QEMU built from `40e3123`.
- 2026-12-26: QEMU patches, `scripts/build-qemu.sh` and example firmware
  not changed (shared downloads would need a rebuild for cleanup alone).
- 2026-12-26: no optimisation, so no benchmark.
- 2026-12-26: merged although 5 tests failed in the full run: each passes
  alone, none is in a file this ticket changed (see Tests). The two AVR
  failures became ticket 103.

## Rejected approaches

- One helper for the four `the_*_cells_of_08x_run` loops of `matrix.rs`:
  the loops are described in TC-089-2 and TC-090-2.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run on `15a6a32` = `origin/dev` `b9d7d48` merged, load 6 to 12) | exit 101; 41 binaries, 812 passed, 5 failed, 8 ignored. Failed: `avr` `package_layout_is_found_from_any_directory`, `list_targets_names_missing_rtl_programs` (`Text file busy`); `esp32` `espnow::speed_medium::esp32_receiver_gets_the_counters_in_order`, `broadcast_reaches_the_boards_in_range` (`serve did not exit within 10 s`); hygiene `repository_passes_hygiene_check` (30 s timeout) |
| rerun alone: `--test avr -- package_layout_is_found_from_any_directory list_targets_names_missing_rtl_programs` | `ok. 2 passed; 0 failed` |
| rerun alone: `--test esp32 -- espnow::speed_medium::esp32_receiver_gets_the_counters_in_order espnow::speed_medium::broadcast_reaches_the_boards_in_range` | `ok. 2 passed; 0 failed` (21.1 s) |
| rerun alone: `-p lohuwika-emu-hygiene --test repo` | `ok. 1 passed; 0 failed` (7.5 s) |
| `--test package`, `--test package_windows` (`pwsh` 7.4.6), `bridge --test rom`, `bridge --lib` | 11, 5, 19, 144 passed; 0 failed |
| `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo deny check`; hygiene manifest tests | clean; `advisories ok, bans ok, licenses ok, sources ok`; all ok |

After `15a6a32` only `tickets/`, `docs/reviews/` and `CHANGELOG.md` changed.

eval.md: C1 findings table in the review. C2 every changed file has a
finding. C3 above. C4 no error text changed. C5 bugs only in 101 to 103.
C6, C7 no test merged or removed, no expected value changed. C8 no locked
ticket.

## Test changes

None.

## Open points

- K6, K11, K14, K17, K26 (missing tests) and Q7 to Q15 of cleanup 096 (QEMU
  patches): see the review.
- Hygiene check took over 30 s at load about 9 (7.5 s alone).
- Skipped files for the next cleanup: none.

## Last complete PROGRESS.md

Commit 15a6a32.

## Coordinator note (2026-12-26)

The pre-merge full run had 5 failures that passed alone. The coordinator ran
the full suite again on dev 85b617a (`cargo test --workspace --release
--locked --no-fail-fast`): 816 passed, 1 failed. The failure was
`avr::package_layout_is_found_from_any_directory` with `ExecutableFileBusy`,
the race of ticket 103. The espnow and hygiene failures did not repeat.
