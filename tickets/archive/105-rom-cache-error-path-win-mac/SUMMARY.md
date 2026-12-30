# 105 - Summary

- Result: done. `esp32::classic::missing_rom_is_emu028` and
  `rom::esp32_rom_fails_with_a_wrong_image_in_the_fetch_folder` pass on
  Linux, Windows and macOS. Both were bugs in the tests of emu#043, not a
  regression of 099: no product code changed (TC-105-1, TC-105-2).
- Merged into: dev
- Version impact: Z (CHANGELOG entry; no product change)
- Last complete progress: commit `936bb03`,
  `tickets/105-rom-cache-error-path-win-mac/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-26 | Cause is the test of 043, not a65a17a | 043's branch run 51862382646 (2026-12-25 23:12 UTC) failed `classic::missing_rom_is_emu028` on macOS with the same text; a65a17a only shares the "no cache folder" closure. Run c7fd1e4 was green because it is 043's lock commit, before the test existed |
| 2026-12-26 | Fix in the tests, not the code (deviation from rd.md "test is right") | `paths::cache_dir` reads `XDG_CACHE_HOME` only on Linux (emu#018 R10); reading it on macOS and Windows would move the users' cache (behaviour change) |
| 2026-12-26 | TC-105-2 in the same ticket | Found by the first CI run of this branch; hidden on `dev` because the Windows job stopped at the `cli` failure first; area "`bridge/src/rom.rs`, its tests" |
| 2026-12-26 | Merged with the `Emulators` job still running | Only fast tests changed; they run in the `Test` jobs (green on all three). The `Emulators` job of `dev` run 51903277189 ended `##[error]The operation was canceled.` in "Test (speed_medium and speed_slow of esp32, stm32, rtl)" (LoHuWiKa#332); waiting about 1 h would hold the full-run lock |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run on `936bb03` = `origin/dev` `fef8e5e` + this ticket) | exit 0; 41 binaries, 820 passed, 0 failed, 8 ignored (`esp32` `ok. 228 passed; 0 failed; 2 ignored`) |
| CI run 51927469198 on `936bb03` | `Test (ubuntu-24.04)`, `Test (windows-2025)`, `Test (macos-15)`, `Dependencies and licences`: success; `Emulators`: still running at merge |
| CI run 51926479037 on `a81498c` (TC-105-1 only) | macOS success; Windows failed in `esp32_rom_fails_with_a_wrong_image_in_the_fetch_folder` (`cache\rom` against `cache/rom`) |
| `--test esp32 -- classic::missing` with a wrong folder in `paths::cache_dir` (temp copy) | `FAILED. 0 passed; 1 failed` (as wanted) |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok`; all ok |

## Test changes

- TC-105-1: `cli/tests/esp32/classic.rs`: cache variable of each system,
  expected ROM folder per system, damaged path with `Path::join`.
- TC-105-2: `bridge/tests/rom.rs`: expected cache folder joined per part.
- Details and proofs: `docs/TEST_CHANGES.md`.

## Open points

- The `Emulators` CI job (LoHuWiKa#332).
