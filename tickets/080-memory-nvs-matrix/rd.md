# 080 - Memory limits and NVS retention per matrix (esp32, esp32s3)

- Status: blocked
- Difficulty: hard (boundaries per module, reset handling, flash sectors)
- Task: none
- Requested by: Henry
- Locked by: none
- Base: dev
- Branch: ticket/080-memory-nvs
- Merge into: dev
- Needs: 078 (memory and storage section of the matrix on dev)
- Related: 045 (heap, NVS rewrites), 050 (flash wear), 079
- Decision: none
- Version impact: none

## Goal

Sizes from the matrix must hold in the emulator, and stored data must survive
like on the chip. Neither ESP32 nor ESP32-S3 has EEPROM: they store in NVS in
flash. Check RAM/flash/PSRAM limits and NVS retention after reset.

## Requirements

- R1: For each module of the matrix: write and read back a pattern at first
  and last byte of internal RAM heap, PSRAM (if present) and a flash data
  partition. Host checks the pattern sent back over UART.
- R2: Allocation one byte above the free heap fails in firmware (`NULL`);
  firmware reports `alloc-fail <size>`; host checks size = matrix limit minus
  used heap within the documented ESP-IDF overhead.
- R3: NVS: write key, reset target (serve restart with same flash image or
  soft reset), read back equal. Also after a write that crosses a sector.
- R4: NVS full: write until full, firmware reports `ESP_ERR_NVS_NOT_ENOUGH_SPACE`;
  older keys still read back equal.
- R5: Random write/read sequence with fixed seed (override env as in 079).
- R6: Tests in `cli/tests/esp32/memory_matrix.rs`, class after measuring.

## Edge cases and errors

- Module without PSRAM: PSRAM cases not run and counted as "not present" by
  matrix, not as pass.
- Emulator differs from chip: gap test as in 045 R5.

## Affected areas

- `examples/esp32/validate/` or new `examples/<chip>/memory/`
- `cli/tests/esp32/memory_matrix.rs`, `docs/esp32-validation-runtime.md`

## Out of scope

- Flash wear count (050). STM32 EEPROM emulation, AVR EEPROM (later).

## Decisions and assumptions

- 2026-12-21: ESP32/ESP32-S3 first (Henry). Storage kind NVS in flash.
