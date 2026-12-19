# 053 - ESP32-S3 CCOUNT at the CPU clock (240 MHz)

- Status: in-progress
- Difficulty: medium (QEMU CPU clock vs icount)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/053-esp32s3-ccount-clock
- Merge into: dev
- Needs: none
- Related: 045
- Decision: none
- Version impact: Y

## Goal

On the esp32s3 target CCOUNT counts at 40 MHz while ESP-IDF set 240 MHz: cycle-based timing and benchmarks are off by 6x. ESP32 is right.

## Requirements

- R1: The ignored test(s) `gap_esp32s3_cycle_counter_runs_at_240_mhz` in `cli/tests/esp32/validation_runtime.rs` pass without `#[ignore]` (details: `docs/esp32-validation-runtime.md`).

## Out of scope

- Other gaps of 045.
