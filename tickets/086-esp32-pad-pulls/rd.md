# 086 - ESP32, ESP32-S3: internal pull-up of the pads

- Status: blocked
- Difficulty: hard (QEMU GPIO and RTC IO patches, both chips)
- Task: none
- Requested by: matrix run emu#079 (gap, rule of emu#045 R5)
- Locked by: none
- Base: dev
- Branch: ticket/086-esp32-pad-pulls
- Merge into: dev
- Needs: 079 (gap tests on `dev`)
- Related: 045, 079
- Decision: none
- Version impact: Z

## Goal

Firmware that reads an open input with the internal pull-up enabled gets 1 on
the real chip. The emulator returns 0 on every ESP32-S3 pad and on the ESP32
pads that the RTC IO block controls (GPIO0, 2, 4, 12 to 15, 25 to 27, 32,
33). Patch 0014 takes the pull-up only from the IO_MUX of ESP32 GPIO0 to
GPIO31. Found by the matrix run emu#079 (`pull-up` cells).

## Requirements

- R1: an input pad that the engine has not driven reads 1 with the internal
  pull-up on and 0 with the pull-down on, on every pad of
  `bridge/data/matrix/<chip>.toml` with `pull-up` / `pull-down`, both chips.
  Pull-up and pull-down come from IO_MUX and, for RTC pads, from the RTC IO
  registers that ESP-IDF `gpio_pullup_en` writes.
- R2: a level the engine drives wins over the pull resistor, as now.
- R3: the `pull-up` cells of emu#079 pass: the ignored tests
  `esp32_gap_086`, `esp32s3_gap_086` in `cli/tests/esp32/matrix.rs` lose
  their `#[ignore]`, and `pull_up_today` is removed with them.

## Edge cases and errors

- Pull-up and pull-down both on: the real chip gives an undefined level;
  the emulator keeps the pull-up (assumed, document it).
- Input-only pads (ESP32 GPIO34 to 39) have no pull resistors: unchanged.

## Affected areas

- `qemu/patches/`: new patch for the ESP32-S3 IO_MUX pull bits and the ESP32
  RTC IO pull bits.
- `cli/tests/esp32/matrix.rs`: remove the `#[ignore]` of the gap tests.

## Out of scope

- Other functions of the matrix run.

## Decisions and assumptions

- 2026-12-25: found by emu#079; the gap tests and the test of today's
  behaviour are in `cli/tests/esp32/matrix.rs`.
