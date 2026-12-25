# 088 - ESP32, ESP32-S3: I2C master signals on the GPIO matrix pins

- Status: blocked
- Difficulty: expert (I2C models, GPIO matrix output signals, ESP32-S3 has no I2C model)
- Task: none
- Requested by: matrix run emu#079 (gap, rule of emu#045 R5)
- Locked by: none
- Base: dev
- Branch: ticket/088-i2c-pins
- Merge into: dev
- Needs: 079 (gap tests on `dev`)
- Related: 045, 079
- Decision: none
- Version impact: Z

## Goal

An I2C master on any output pad drives SCL and SDA through the GPIO matrix.
In the emulator no edge reaches the pins: the ESP32 I2C model has no pin
output, the ESP32-S3 machine has no I2C model (`EMU017`). A board with an
I2C device cannot see the bus. Found by the matrix run emu#079 (`i2c`
cells: 0 edges on SCL during an address probe).

## Requirements

- R1: an address probe of ESP-IDF `i2c_master_probe` (100 kHz) on any pad
  with `i2c` in the chip matrix gives at least 9 clock pulses on SCL and the
  start condition on SDA, as edges or pulses of the endpoint, both chips.
- R2: the `i2c` cells of emu#079 pass: the ignored tests `esp32_gap_088`,
  `esp32s3_gap_088` lose their `#[ignore]`, and `i2c_today` is removed.

## Edge cases and errors

- No device answers: NACK after the address, the probe returns
  `ESP_ERR_NOT_FOUND` within its timeout; no hang.

## Affected areas

- `qemu/patches/`, `qemu/hooks/`: I2C signals to the GPIO matrix.
- `cli/tests/esp32/matrix.rs`.

## Out of scope

- I2C device models (traffic with a slave): later ticket.

## Decisions and assumptions

- 2026-12-25: found by emu#079; the gap tests and the test of today's
  behaviour are in `cli/tests/esp32/matrix.rs`.
