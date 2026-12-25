# 089 - Progress

Updated: 2026-12-25 09:00 UTC

## State

New GPSPI2 master model for both chips in progress (QEMU patch, new file
`hw/misc/lohuwika_esp32_gpspi.c` created by the patch). Build in a private
QEMU tree; the shared QEMU stays untouched.

## Next step

Build, run `gap_089` with the new QEMU, then tests, docs, merge.

## Decisions and assumptions

- 2026-12-25: one new model for both chips (register layout per chip), mapped
  above the machine's SPI2 region, instead of a change of
  `hw/ssi/esp32_spi.c`. That file is the flash controller of SPI0 and SPI1;
  the ESP32-S3 has no SPI2 model at all.
- 2026-12-25: wire timing as in emu#088 (steps played by a timer, the timer
  held at now during a report).

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None yet.

## Open problems
