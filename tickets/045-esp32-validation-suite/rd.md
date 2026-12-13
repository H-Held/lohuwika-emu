# 045 - ESP32 and ESP32-S3 validation suite against the datasheets

- Status: in-progress
- Difficulty: hard (three layers: pin table, firmware at run time, circuit faults in MSpice)
- Task: none
- Requested by: Lucas
- Locked by: Livadlol
- Base: dev
- Branch: ticket/045-esp32-validation-suite
- Merge into: dev
- Needs: none
- Related: 021, 022, 025, 044, 046 to 056 (gaps found here), MSpice#135 (electrical faults)
- Decision: none
- Version impact: none (tests and docs only)

## Goal

Know before hardware how close the `esp32` and `esp32s3` targets are to the
real chips: every pin with its official functions and none it must not
have, module against bare chip, memory sizes per module, run-time memory,
NVS wear, ISR with serial output, compute limits, start-up, Wi-Fi. Gaps
become bug tickets, not hidden.

## Requirements

- R1: Own reference table of the datasheet pin functions per chip; test pin
  set, outputs, inputs, ADC, DAC, touch, strapping, UART default pins,
  module flash/PSRAM pins.
- R2: Negative: no pin offers a mode the chip cannot have; missing pads give
  `P0002`, `out` on input-only pads `P0010`.
- R3: Every module of `bridge/data/esp32-modules.txt` starts; sizes match
  name and chip; every flash and PSRAM size selectable.
- R4: Firmware `validate` (both chips) reports heap, memory fill, NVS
  write cycles, ISR + printf behaviour, compute limits, start-up; tests
  compare with the real chip (part B, docs/esp32-validation-runtime.md).
- R5: Where the target differs from the chip: test with
  `#[ignore = "gap emu#NNN: ..."]` plus a test of today's behaviour, and a
  bug ticket.
- R6: All assumptions in docs/esp32-validation.md and
  docs/esp32-validation-runtime.md.

## Edge cases and errors

- ESP32 GPIO20: PICO-V3 only; kept (assumed).
- ESP32 8 MiB PSRAM: 4 MiB mapped (himem not modelled).

## Affected areas

- `bridge/src/qemu_reference.rs` (new), `bridge/src/qemu.rs` (test module line), `cli/tests/esp32/validation_*.rs`, `cli/tests/esp32.rs` (module lines), `examples/esp32*/validate`, `scripts/build-examples-esp32.sh`, docs.

## Out of scope

- Fixing the gaps (046 to 049). No change of target behaviour.

## Decisions and assumptions

- 2026-12-13: Electrical faults (hot plug with only ceramic capacitors, data lines before power, ADC overvoltage, brown-out) in MSpice#135: the emulator has no voltages (assumed).
- 2026-12-13: Gap tests ignored, not failing: keeps CI green, the gap stays visible and has a ticket (assumed).
