# 056 - Closer instruction timing than 4 ns per instruction

- Status: in-progress
- Difficulty: medium (documentation only; every bound needs a measured or cited number)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/056-instruction-timing
- Merge into: dev
- Needs: 053 (cycle counter of the ESP32-S3, done)
- Related: 045
- Decision: [closed: A](../../decisions/closed/2026-12-20-056-instruction-timing.md)
- Version impact: Z

## Goal

QEMU runs 1 instruction per 4 ns (-icount shift=2): taken branches, FPU and memory wait states cost the same. Loops run faster than on the chip. Only document the error bounds (decision A).

## Requirements

- R1: `docs/esp32-validation-runtime.md` has a subsection `Instruction timing:
  error bounds` for `esp32` and `esp32s3`: 4 ns per instruction of any kind
  (0.96 cycles at 240 MHz); test loop 808 us in the emulator, at least 833 us
  on the chip; not modelled: taken branches, FPU, memory and flash wait
  states, cache misses; no upper bound of the real time, so not for
  cycle-level timing.
- R2: Behaviour unchanged: `gap_instruction_timing_is_cycle_accurate` stays
  `#[ignore]`; no change of QEMU, `-icount shift=2` or golden times.

## Out of scope

- Other gaps of 045.

## Decisions and assumptions

- 2026-12-21: Henry, decision A: error bounds only. 808 us and 833 us
  (200000 instructions x 1 cycle / 240 MHz) from section 5 of the doc.
