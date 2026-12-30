# 100 - CI package jobs: ESP32 ROMs and examples for the esp32 package run

- Status: blocked
- Difficulty: easy (two CI steps and one `Need` line; CI runs only on tags or by hand)
- Task: none
- Requested by: Dennis's AI (found in emu#043, 2026-12-25)
- Locked by: none
- Base: dev
- Branch: ticket/100-ci-esp32-package
- Merge into: dev
- Needs: none
- Related: 043, 018
- Decision: [2026-12-25-100-ci-esp32-package.md](../../decisions/closed/2026-12-25-100-ci-esp32-package.md), open: [2026-12-30-100-package-jobs-toolchains.md](../../decisions/open/2026-12-30-100-package-jobs-toolchains.md)
- Version impact: none

## Goal

emu#043 added `package_runs_esp32_blink_offline` to `cli/tests/package_run.rs`
and `examples/esp32/` to both packages. The CI jobs of emu#018 do not carry
the inputs for it yet: the Linux job `package` runs `package_run --ignored`
in a container without network, but passes only `ESP32S3_ROM_PATH`; the
Windows job gets only `downloads/examples/esp32s3/*.bin` from the artifact
`qemu-windows`. Without this ticket the next `package` run (tag or by hand)
fails in `package_runs_esp32_blink_offline` with `offline run needs
ESP32_ROM_PATH (emu#043)`, and the Windows package has no `examples/esp32/`.

## Requirements

- R1: Job `package` copies `downloads/esp32/rom/esp32-v3-rom.bin` and
  `esp32-v3-rom-app.bin` to `/tmp/r2/` and passes
  `-e ESP32_ROM_PATH=/r2/esp32-v3-rom.bin -e ESP32_ROM_APP_PATH=/r2/esp32-v3-rom-app.bin`
  to `docker run`. All 6 tests of `package_run --ignored` pass there.
- R2: Artifact `qemu-windows` also carries `downloads/examples/esp32/*.bin`;
  `scripts/package.ps1` gets `Need 'examples/esp32/blink.bin'
  'build-examples-esp32.sh'`; the Windows package ships
  `examples/esp32/blink.bin`.

## Edge cases and errors

- ROM file missing in the job: the copy step fails (no silent skip).

## Affected areas

- `.github/workflows/rust.yml` (jobs `package`, `qemu-windows`),
  `scripts/package.ps1`, `cli/tests/package_windows.rs` (missing input case).

## Out of scope

- Shipping the ROM images (018 R10, 043).

## Decisions and assumptions

- 2026-12-25: `.github/` is protected; change only with Henry's answer.
- 2026-12-30: decision A (Henry).
- 2026-12-30: the change of decision A is on the ticket branch. Both package jobs stop earlier for older reasons: new question.
