# 078 - Chip matrix file: pins × functions, memory, non-volatile storage

- Status: in-progress
- Difficulty: medium (data from datasheets, format, replaces own table of 045)
- Task: none
- Requested by: Henry
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/078-chip-matrix-format
- Merge into: dev
- Needs: none
- Related: 045 (archived, own reference table), 079, 080, LoHuWiKa#211
- Decision: none
- Version impact: Y

## Goal

One machine-readable file per chip describes what the real chip can do: every
pin with every function, memory sizes, kind of non-volatile storage. Tests
079 and 080 are generated from it. A new chip counts as supported only when its
matrix is green. Start: `esp32`, `esp32s3`.

## Requirements

- R1: `bridge/data/matrix/<chip>.toml` for `esp32` and `esp32s3`: per GPIO the
  functions (input, output, pull-up, pull-down, open-drain, ADC channel, DAC,
  touch, PWM via LEDC, UART/I2C/SPI via GPIO matrix or IO_MUX, strapping,
  input-only), memory (internal RAM, RTC RAM, flash and PSRAM per module),
  non-volatile storage kind `nvs-flash` with sector size.
- R2: Each entry names its source (datasheet section and version, or ESP-IDF
  `soc_caps.h` file and tag).
- R3: Loader in `bridge` with schema check. Bad file: error `EMU090` with
  `matrix <file>: <field>: <reason>`.
- R4: The own reference table of 045 is checked against the matrix: a test
  fails on any difference (pin, function).
- R5: `docs/TESTING.md`: rule "new chip supported only with matrix file and
  green 079/080 tests"; format description in `docs/chip-matrix.md`.

## Edge cases and errors

- Pin missing in chip (for example GPIO 20 on `esp32`): not in file; test
  checks that a missing pin is refused with existing `P0002`.
- Unknown function name: `EMU090`.
- Module pins taken by flash/PSRAM: marked per module, like
  `bridge/data/esp32-modules.txt`.

## Affected areas

- `bridge/data/matrix/` (new), `bridge/src/` (loader), `bridge/tests/matrix.rs` (new)
- `docs/TESTING.md`, `docs/chip-matrix.md` (new)

## Out of scope

- STM32, AVR (later tickets). Running the functions (079).

## Decisions and assumptions

- 2026-12-21: start with `esp32` and `esp32s3` (Henry).
- 2026-12-21: TOML, like the other data files (assumed).
- 2026-12-21: error code `EMU090`, next free after `EMU089` on 2026-12-21 (assumed).
