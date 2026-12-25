# 089 - ESP32, ESP32-S3: SPI2 master transfers and signals on the pins

- Status: blocked
- Difficulty: expert (GPSPI models, GPIO matrix signals)
- Task: none
- Requested by: matrix run emu#079 (gap, rule of emu#045 R5)
- Locked by: none
- Base: dev
- Branch: ticket/089-spi-master-pins
- Merge into: dev
- Needs: 079 (gap tests on `dev`)
- Related: 045, 079
- Decision: none
- Version impact: Z

## Goal

SPI2 (GPSPI) as master clocks SCLK and MOSI out and samples MISO on any pad
through the GPIO matrix. In the emulator a transfer of ESP-IDF
`spi_device_queue_trans` never ends (`ESP_ERR_TIMEOUT` after 20 ms), no
edge reaches SCLK and MISO is not read. ESP32-S3 has no GPSPI2 model.
Found by the matrix run emu#079 (`spi-out`, `spi-in` cells).

## Requirements

- R1: one byte at 1 MHz, mode 0, on SPI2 ends within 1 ms and gives 8 clock
  pulses on SCLK and the bits on MOSI, on any pad with `spi-out`, both chips.
- R2: MISO on any pad with `spi-in` reads the engine's level: 0xff for 1,
  0x00 for 0.
- R3: the `spi-out` and `spi-in` cells of emu#079 pass: the ignored tests
  `esp32_gap_089`, `esp32s3_gap_089` lose their `#[ignore]`, and
  `spi_today` is removed.

## Edge cases and errors

- Bus freed and set up again for the next pad: works as often as needed.

## Affected areas

- `qemu/patches/`, `qemu/hooks/`: GPSPI2 model and matrix signals.
- `cli/tests/esp32/matrix.rs`.

## Out of scope

- SPI device models, SPI3, DMA transfers.

## Decisions and assumptions

- 2026-12-25: found by emu#079; the gap tests and the test of today's
  behaviour are in `cli/tests/esp32/matrix.rs`.
