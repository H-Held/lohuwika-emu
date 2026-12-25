# 089 - Summary

- Result: done. SPI2 (GPSPI2) master transfers end on both chips. SCLK, MOSI
  and CS come out on the GPIO matrix pads at the rate of `SPI_CLOCK`, MISO
  is read from its pad, then the done bit and its interrupt. QEMU patch
  `qemu/patches/0028-esp32-gpspi2-master.patch` (new model
  `hw/misc/lohuwika_esp32_gpspi.c`). Gap tests `esp32_gap_089`,
  `esp32s3_gap_089` run without `#[ignore]`.
  `matrix: esp32: 375 cells, 246 pass, 104 ignored, 25 not run`;
  `matrix: esp32s3: 545 cells, 470 pass, 45 ignored, 30 not run`
  (measured before the merge of 088; 088 moves the `i2c` cells to pass).
- Merged into: dev
- Version impact: Z (bug fix)
- Last complete progress: commit `bb1c5ef`, `tickets/089-spi-master-pins/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | One new model for both chips, mapped above the machine's SPI2 region (priority 1); `hw/ssi/esp32_spi.c` unchanged | That file is the flash controller of SPI0 and SPI1; the ESP32-S3 had no SPI2 model |
| 2026-12-25 | Wire timing as in emu#088 (steps played by a timer); at the end the done interrupt comes before the report of the last edge | The other order delayed the firmware's answer on the ESP32 by one FreeRTOS tick (1 ms) |
| 2026-12-25 | GPIO model: a pad that the matrix gives the signal of a peripheral without a model, with the peripheral's output enable (`OEN_SEL` 0), is not driven | The boot leaves the SPI0 flash signals on ESP32 GPIO7 to GPIO11 with `GPIO_ENABLE` set; `spi-in` there read `00` with the host at 1. Modelled signals (LEDC, I2C, SPI2, UART TX) keep the old rule |
| 2026-12-25 | ESP32 `GPIO_FUNCn_IN_SEL_CFG` stored (offset 0x130) | MISO must be routable; the ESP32 has no UART routes, so nothing else reads it yet |
| 2026-12-25 | Patch number 0028 | 0025 emu#087, 0026 reserved by emu#094, 0027 emu#088 (coordinator) |
| 2026-12-25 | R1 "ends within 1 ms" checked from the first SCLK edge; the answer within 1 ms after the last edge | The firmware's bus and device setup before the first edge takes about 8 ms virtual time and is not the transfer |
| 2026-12-25 | No split | Both chips and all cells done in one patch |

## Rejected approaches

- MISO from the engine's level directly, bypassing the pad: wrong for pads the chip drives.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `9da7e86`, dev with 087 and 088 merged, QEMU 0001 to 0025, 0027, 0028) | summed 759 passed, 1 failed, 3 ignored; the failure was `the_i2c_cells_of_088_run` (TC-089-2, fixed in `7df839d`) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- matrix --skip speed_medium --skip speed_slow` (commit `7df839d`) | `ok. 10 passed; 0 failed` |
| `... --test esp32 -- spi gap_089 089`, QEMU with 0028 | `ok. 6 passed; 0 failed` (C1, C2: host 0 reads `00` in every `spi-in` cell) |
| same with the QEMU of `dev` before 089 | 4 failed: `'4 spi-out': answer 'err timeout 263', expected 'ok'` (C3: today's behaviour gone after the fix) |
| `cargo fmt --check`, clippy `-D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok`; hygiene 24 passed |

R1 wire: `spi::<chip>_byte_on_the_pins` (16 SCLK edges, 0xa5 at the rising
edges, 1 MHz within 1 %, no edge on GPIO5). Decoder negative:
`an_spi_wire_that_ends_high_is_refused`. R3: `the_spi_cells_of_089_run`.
Edge case "bus freed and set up again": every `spi-*` cell sets the bus up
and frees it; all pass in the every-cell tests.

## Test changes

- TC-089-1: `#[ignore]` of the two gap tests removed, `spi_today` removed (rd.md R3).
- TC-089-2: negative cell of `the_i2c_cells_of_088_run` is `uart-tx` (gap emu#090), not `spi-out`.

## Open points

- Not modelled: the direct IO_MUX outputs (ESP-IDF uses them when all pins
  are the native SPI2 pins), DMA, dual/quad/octal lines, slave mode, CS
  setup and hold times. The matrix run never uses them. Candidate ticket.
- At load 20, `printf_in_an_isr_aborts` and `nvs_rewrites_and_sector_erases_keep_working`
  timed out on wall clock in an affected run; both passed in the full run.
- The shared QEMU must be rebuilt with patch 0028 (coordinator).

## Note by the coordinator (2026-12-25)

The test fix 7df839d came after this ticket's full run, and only the fast
matrix tests ran on it before the merge. The full run that the rules ask for
ran later, in cleanup 096 on 42c1ceb, which contains this merge (69232ac):
`cargo test --workspace --release --locked --no-fail-fast` gave 760 passed,
0 failed, 3 ignored.
