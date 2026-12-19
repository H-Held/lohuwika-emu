# 051 - Flash sector erase takes real time

- Status: in-progress
- Difficulty: medium (erase busy time in the QEMU SPI flash model)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/051-flash-erase-time
- Merge into: dev
- Needs: none
- Related: 045
- Decision: none
- Version impact: Y

## Goal

A 4 KiB sector erase takes about 45 ms typ. on the chip; the emulator needs 0.1 to 0.2 ms, so NVS and OTA timing look far too good.

## Requirements

- R1: The ignored test(s) `gap_sector_erase_takes_real_time` in `cli/tests/esp32/validation_runtime.rs` pass without `#[ignore]` (details: `docs/esp32-validation-runtime.md`).

## Out of scope

- Other gaps of 045.
