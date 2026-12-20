# 056 - Closer instruction timing than 4 ns per instruction

- Status: blocked
- Difficulty: expert (QEMU -icount is not cycle accurate)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: none
- Base: dev
- Branch: ticket/056-instruction-timing
- Merge into: dev
- Needs: 053 (cycle counter of the ESP32-S3)
- Related: 045
- Decision: [open](../../decisions/open/2026-12-20-056-instruction-timing.md)
- Version impact: Y

## Goal

QEMU runs 1 instruction per 4 ns (-icount shift=2): taken branches, FPU and memory wait states cost the same. Loops run faster than on the chip. Possibly only document error bounds.

## Requirements

- R1: The ignored test(s) `gap_instruction_timing_is_cycle_accurate` in `cli/tests/esp32/validation_runtime.rs` pass without `#[ignore]` (details: `docs/esp32-validation-runtime.md`).

## Out of scope

- Other gaps of 045.
