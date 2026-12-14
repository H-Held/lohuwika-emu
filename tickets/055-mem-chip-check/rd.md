# 055 - `mem`: refuse an ESP32 ELF with an ESP32-S3 module

- Status: in-progress
- Difficulty: easy
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/055-mem-chip-check
- Merge into: dev
- Needs: none
- Related: 045
- Decision: none
- Version impact: Y

## Goal

`mem` with an ESP32-S3 ELF and an ESP32 module gives EMU011; the reverse gives exit 0 and an S3 table.

## Requirements

- R1: The ignored test(s) `gap_mem_refuses_an_esp32_elf_for_an_esp32s3_module` in `cli/tests/esp32/validation_runtime.rs` pass without `#[ignore]` (details: `docs/esp32-validation-runtime.md`).

## Out of scope

- Other gaps of 045.
