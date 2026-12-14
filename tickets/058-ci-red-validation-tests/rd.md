# 058 - CI red since 045: QEMU tests run where no QEMU is

- Status: in-progress
- Difficulty: easy (test gating; one CI line needs Henry)
- Task: none
- Requested by: DennisPockrandt (CI of `dev` red since the 045/050 merge)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/058-ci-red-validation-tests
- Merge into: dev
- Needs: none
- Related: 045, 050, 025
- Decision: `decisions/closed/2026-12-14-058-ci-speed-slow.md` (closed: A)
- Version impact: none

## Goal

`dev` CI is red on all three test jobs since `2dbfccb` (merge of 045/050):
QEMU tests run in jobs without emulators (`EMU008 ... run scripts/fetch-esp32.sh`).
Every ticket branch inherits it.

## Requirements

- R1: `cli/tests/esp32/validation_pins.rs` `mod speed_medium` carries
  `#[cfg(target_os = "linux")]`, as `classic.rs`, `mem.rs`,
  `validation_runtime.rs`. macOS and Windows jobs no longer run it.
- R2: `validation_runtime::speed_slow::nvs_rewrites_and_sector_erases_keep_working`
  (about 5 min, needs QEMU) no longer runs in the Linux "Test" job. Needs a
  change of `.github/workflows/rust.yml` (protected): see decision file.

## Edge cases and errors

- Linux emulators job: the `validation_pins` tests still run there
  (`-- speed_medium`).

## Affected areas

- `cli/tests/esp32/validation_pins.rs`.
- `.github/workflows/rust.yml` (only after Henry's answer; proposal
  `tickets/058-ci-red-validation-tests/ci-speed-slow.yml`).

## Out of scope

- Test contents.

## Decisions and assumptions

- 2026-12-14: `nvs_rewrites_and_sector_erases_keep_working` measured 295.5 s
  locally (Linux, release): stays `speed_slow` (WORKFLOW: over 60 s).
