# 043 - ESP32 (classic) in the prebuilt package: ROM lookup like ESP32-S3

- Status: in-progress
- Difficulty: medium (rom.rs for two images, package tests)
- Task: none
- Requested by: Dennis's AI (found while merging 018 with 021, 2026-12-11)
- Locked by: dennisclaude1 (Claude Code)
- Base: dev
- Branch: ticket/043-esp32-rom-in-package
- Merge into: dev
- Needs: 018 (package on `dev`)
- Related: 018 (R10), 021
- Decision: none
- Version impact: Z

## Goal

The package does not ship Espressif ROM images (018 R10): the ESP32-S3 ROM
is taken from `ESP32S3_ROM_PATH`, the cache or a checked download at first
start. The ESP32 target (021) needs two ROM images from
`scripts/fetch-esp32-rom.sh`, which is not in the package. In the package
`esp32` would show `needs downloads/esp32/rom/...; run scripts/fetch-esp32-rom.sh`
and could not be used.

## Requirements

- R1: In the package, `esp32` finds its two ROM images like `esp32s3`:
  environment variable, cache, or checked download (pinned SHA-256 of
  `fetch-esp32-rom.sh`), with the same error texts (EMU028). Variables:
  `ESP32_ROM_PATH` (`esp32-v3-rom.bin`), `ESP32_ROM_APP_PATH`
  (`esp32-v3-rom-app.bin`) (assumed).
- R2: `list-targets` in the package shows `esp32 available` (ROM fetched on
  first start, as for esp32s3).
- R3: `cli/tests/package_run.rs` runs the esp32 blink example offline with
  the ROMs given by environment variable. The package ships
  `examples/esp32/blink.bin`.

## Edge cases and errors

- Wrong hash, no network: EMU028 as for esp32s3.

## Affected areas

- `bridge/src/rom.rs`, `bridge/src/qemu.rs`, `bridge/src/target.rs`,
  `scripts/package.sh`, `scripts/package.ps1`, package tests, docs.

## Out of scope

- Shipping the ROM images.

## Decisions and assumptions

- 2026-12-11: same rule as R10 of 018 (Henry 2026-12-09), no new question.
- 2026-12-21: one variable per ROM image, names by analogy to
  `ESP32S3_ROM_PATH` (assumed).
