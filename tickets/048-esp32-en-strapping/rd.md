# 048 - ESP32 target: `EN` input and strapping pins 0, 2, 5, 12, 15

- Status: in-progress
- Difficulty: medium (as emu#023 for ESP32-S3)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/048-esp32-en-strapping
- Merge into: dev
- Needs: none
- Related: 045
- Decision: none
- Version impact: Y

## Goal

ESP32-S3 has `EN` and strapping latched at reset (emu#023); the ESP32 target has neither, so boot mode and flash-voltage (GPIO12 MTDI) faults at power-on cannot be simulated.

## Requirements

- R1: The ignored test `esp32_has_en_and_strapping_pins` in `bridge/src/qemu_reference.rs` passes without `#[ignore]`; the matching `gap_048_*` test of today's behaviour is removed in the same commit (TC entry).

## Out of scope

- Other gaps of 045.
