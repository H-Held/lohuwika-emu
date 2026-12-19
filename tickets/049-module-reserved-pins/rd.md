# 049 - `serve --module`: refuse the pins the module uses for flash and PSRAM

- Status: in-progress
- Difficulty: medium (pin caps depend on the module)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/049-module-reserved-pins
- Merge into: dev
- Needs: none
- Related: 045
- Decision: none
- Version impact: Y

## Goal

On a module, ESP32 GPIO6-11 (and 16, 17 with PSRAM) and ESP32-S3 GPIO26-32 (and 33-37 with octal PSRAM) are taken by flash/PSRAM. Driving them on the board crashes flash access. The target offers them as outputs. Expected: `P0010` with reason `GPIOn is used by the flash of module '<name>'` (wording assumed).

## Requirements

- R1: The ignored test `module_refuses_its_flash_and_psram_pins` in `bridge/src/qemu_reference.rs` passes without `#[ignore]`, with `pin_caps` replaced by the new module-aware caps (TC entry); `every_module_starts_and_lists_the_chip_pins` in `cli/tests/esp32/validation_pins.rs` then expects the reserved pins gone.

## Out of scope

- Other gaps of 045.
