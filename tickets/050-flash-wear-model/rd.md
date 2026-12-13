# 050 - Flash wear: erase limit per sector, warning or error

- Status: in-progress
- Difficulty: medium (erase hook in the QEMU flash model, counter in the bridge core, serve options)
- Task: none
- Requested by: Lucas (found by emu#045; limit per test: Lucas, 2026-12-13)
- Locked by: Livadlol
- Base: dev
- Branch: ticket/045-esp32-validation-suite (done together with 045, assumed)
- Merge into: dev
- Needs: none
- Related: 045, 051 (erase time)
- Decision: none
- Version impact: Y (new serve options, codes EMU045, EMU046)

## Goal

NOR flash (NVS, the "EEPROM" of the ESP32) lasts a rated number of erase
cycles per sector (typ. 100k). A test sets this limit itself and learns when
the firmware wears a sector out: as warning or as error.

## Requirements

- R1: `serve --flash-endurance <cycles>` (1 to 4294967295) on `esp32`,
  `esp32s3`. The bridge counts erases per 4 KiB sector (all erase commands
  of the SPI flash model; a 32 KiB/64 KiB/chip erase counts every sector in it).
- R2: `--flash-endurance-action warn` (default): the first erase past
  `<cycles>` of a sector prints once per sector
  `warning EMU045: erase <n> of flash sector 0x<6 hex> exceeds the endurance of <cycles> cycles`;
  the session goes on.
- R3: `--flash-endurance-action error`: same erase ends the session:
  `error EMU046: erase <n> of flash sector 0x<6 hex> exceeds the endurance of <cycles> cycles`, exit 1.
- R4: Without `--flash-endurance`: as before (counted, nothing reported).

## Edge cases and errors

- `--flash-endurance 0` or not a number: `error EMU006: invalid value '<v>' for '--flash-endurance'; expected 1 to 4294967295`.
- Unknown action: `error EMU006: invalid value '<v>' for '--flash-endurance-action'; expected warn or error`.
- Action without limit: `error EMU006: '--flash-endurance-action' needs '--flash-endurance <cycles>'`.
- Other target: `error EMU006: '--flash-endurance' needs target esp32 or esp32s3, not '<target>'`.
- Bad `endurance` line to QEMU: `EMU015 unknown command`.

## Affected areas

- `bridge/include/mspice_emu.h` (`mspice_emu_flash_erase`, ABI 1 without new number), `qemu/hooks/mspice_emu_core.c`, `qemu/patches/0012-flash-erase-count.patch`, `bridge/src/{error,line_child,qemu,target,lib}.rs`, `cli/src/commands.rs`, `cli/README.md`, tests `bridge/tests/abi.rs`, `cli/tests/esp32/validation_runtime.rs`.

## Out of scope

- Data errors of a worn sector (stuck bits, failed verify). The limit is reported, the data stay correct (assumed: the report is what a test needs).
- Erase time (051).

## Decisions and assumptions

- 2026-12-13: Codes EMU045, EMU046 from the memory range EMU040 to EMU049 (022).
- 2026-12-13: Report at the first erase past the limit, once per sector (assumed: no flood of lines).
