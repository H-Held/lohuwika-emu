# 089 - Progress

Updated: 2026-12-25 09:55 UTC

## State

Done on the branch: QEMU patch `0028-esp32-gpspi2-master.patch` (new model
`hw/misc/lohuwika_esp32_gpspi.c`, both chips; GPIO pad release for
unmodelled peripheral signals), gap tests of 089 without `#[ignore]`,
`spi_today` removed (TC-089-1), new tests `the_spi_cells_of_089_run`,
`an_spi_wire_that_ends_high_is_refused`, `spi::<chip>_byte_on_the_pins`,
docs, changelog. No split needed. QEMU is built in the ticket's own
downloads tree.

## Next step

Official build with `sh scripts/build-qemu.sh`, the whole `esp32` test
binary, then the machine lock (`hold.sh 089`), merge `dev`, full run, merge.

## Decisions and assumptions

- 2026-12-25: one new model for both chips (register layout per chip), mapped
  above the machine's SPI2 region (priority 1), instead of a change of
  `hw/ssi/esp32_spi.c`. That file is the flash controller of SPI0 and SPI1;
  the ESP32-S3 has no SPI2 model at all.
- 2026-12-25: wire timing as in emu#088 (steps played by a timer, the timer
  held at now during a report). At the end the done interrupt comes before
  the report of the last edge: the other order delayed the firmware's
  answer on the ESP32 by one FreeRTOS tick (1 ms).
- 2026-12-25: patch number 0028. 0025 belongs to emu#087, 0026 to emu#088
  and emu#094 (both use it), 0027 stays free for their renumbering. Checked:
  0028 applies after 0001 to 0024, also with 0025 and both 0026 patches.
- 2026-12-25: GPIO model: a pad that the matrix gives the signal of a
  peripheral without a model, with the peripheral's output enable (OEN_SEL
  0), is not driven. Found: the boot leaves the SPI0 flash signals on ESP32
  GPIO7 to GPIO11 with `GPIO_ENABLE` set; `spi-in` on them read `00` with
  the host at 1. Modelled signals (LEDC, I2C, SPI2, UART TX) keep the old
  rule. One hunk after the line of `outside`, so it applies with and
  without 0025 (emu#087 changes the `enable` line).
- 2026-12-25: ESP32 `GPIO_FUNCn_IN_SEL_CFG` stored (offset 0x130), so MISO
  can be routed. The ESP32 has no UART routes (`uart_count` 0), so nothing
  else reads it yet.
- 2026-12-25: R1 "ends within 1 ms" checked from the first SCLK edge: the
  bus and device setup of the firmware before it takes about 8 ms of
  virtual time and is not part of the transfer. The answer comes within
  1 ms after the last edge.

## Rejected approaches

- MISO from the engine's level directly (bypassing the pad): wrong for pads
  the chip really drives.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- spi gap_089 089` (QEMU with 0028, private build) | `ok. 6 passed; 0 failed` |
| same with the QEMU of `dev` | 4 failed: `answer 'err timeout 263', expected 'ok'` (C1, C3 before) |

## Test changes

- TC-089-1: `#[ignore]` of the two gap tests removed, `spi_today` removed
  (rd.md R3), `gap()` no longer lists the `spi-out` and `spi-in` cells.

## Open problems

- The direct IO_MUX outputs (ESP-IDF uses them when all pins are the native
  SPI2 pins) are not modelled; the matrix run never uses them.
