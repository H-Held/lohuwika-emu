# 085 - `serve --module` offers pads that have no module pin

- Status: in-progress
- Difficulty: medium (target pin list, module data, CLI tests with QEMU)
- Task: none
- Requested by: cleanup 083 (F11), open point of 078
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/085-module-pads-without-pin
- Merge into: dev
- Needs: none
- Related: 049, 078, 083
- Decision: none
- Version impact: Z

## Goal

A board can only use pins the module brings out. The chip matrix lists the
pads without a module pin as `not_led_out` (emu#078): ESP32 GPIO37 and
GPIO38 on ESP32-WROOM-32E and ESP32-WROVER-E; on ESP32-S3-WROOM-1 GPIO26
without PSRAM, GPIO33 and GPIO34 (see `bridge/data/matrix/*.toml`).
`serve --module` still offers these pads, and a pinmap with them is
accepted. The board then uses a pin that does not exist.

## Requirements

- R1: with `--module <name>`, a pad in `not_led_out` of that module is
  offered without modes, like a pin the flash uses (emu#049).
- R2: a pinmap with such a pad is refused with `P0010` and
  `invalid value for 'pin' in 'pinmap': <pin> has no pin on module
  '<module>'`, and `serve` exits with 1. (assumed text)
- R3: without `--module`, and on modules where the pad has a pin, the pad
  works as before.
- R4: the target agrees with the matrix (`target_agrees_with_the_matrix`
  also compares `not_led_out`).

## Edge cases and errors

- A pad that is both in `flash_pins`/`psram_pins` and `not_led_out` cannot
  exist: the loader refuses a pin listed twice.
- Order of reasons: flash and PSRAM first, then `not_led_out`.

## Affected areas

- `bridge/src/module.rs`: pads without module pin per module.
- `bridge/src/qemu.rs`: `pin_caps`, `module_use`, pinmap check.
- `bridge/src/qemu_reference.rs`: matrix comparison.
- `cli/tests/esp32/validation_pins.rs`: refused and accepted pads.
- `cli/README.md`, `CHANGELOG.md`.

## Out of scope

- Matrix files and their format.
- Modules of other chips.

## Decisions and assumptions

- 2026-12-25: the error text of R2 is new. It follows the text of emu#049.
  (assumed)
- 2026-12-25: `bridge/src/qemu.rs` is in the areas of 018 and 063 now.
  Take this ticket after one of them merged, or merge their changes early.
