# 087 - ESP32, ESP32-S3: an open-drain output high releases the line

- Status: blocked
- Difficulty: medium (QEMU GPIO patch, protocol check)
- Task: none
- Requested by: matrix run emu#079 (gap, rule of emu#045 R5)
- Locked by: none
- Base: dev
- Branch: ticket/087-open-drain-release
- Merge into: dev
- Needs: 079 (gap tests on `dev`)
- Related: 045, 079
- Decision: none
- Version impact: Z

## Goal

An open-drain output that writes 1 releases the line; the input then reads
the level of the board (wired AND). The emulator treats it as push-pull: the
input reads the pin's own 1 although the engine drives 0. A board with a
shared open-drain line (I2C, one-wire, interrupt lines) behaves wrong.
Found by the matrix run emu#079 (`open-drain` cells).

## Requirements

- R1: with `GPIO_PINn_PAD_DRIVER` set and output 1, `GPIO_IN` shows the
  engine's level of the pin (0 or 1), both chips.
- R2: with output 0 the pad drives 0 as now; the endpoint reports level 0.
- R3: the endpoint does not report a driven 1 for a released open-drain pin
  where the protocol can tell it (LoHuWiKa DRAFT.md: check whether a
  released level exists; if not, a decision in LoHuWiKa first).
- R4: the `open-drain` cells of emu#079 pass: the ignored tests
  `esp32_gap_087`, `esp32s3_gap_087` lose their `#[ignore]`, and
  `open_drain_today` is removed.

## Edge cases and errors

- Push-pull output (pad driver 0) with the engine driving the other level:
  `GPIO_IN` keeps the own output, as now.

## Affected areas

- `qemu/patches/`: GPIO model, pad driver bit.
- `cli/tests/esp32/matrix.rs`: remove the `#[ignore]`.

## Out of scope

- Other functions of the matrix run.

## Decisions and assumptions

- 2026-12-25: found by emu#079; the gap tests and the test of today's
  behaviour are in `cli/tests/esp32/matrix.rs`.
