# 098 - Progress

Updated: 2026-12-25 11:45 UTC

## State

Fix written in `qemu/patches/0028-esp32-gpspi2-master.patch`: `gpspi_read`
and `gpspi_write` take the byte offset in the register; writes merge the
bytes with `deposit32`, reads use `extract32`. Test firmware
`examples/esp32-spi-bytes` (image `spi_bytes`), tests
`cli/tests/esp32/spi_bytes.rs`.

## Next step

Build firmware and QEMU, run the new tests with the old and the new QEMU.

## Decisions and assumptions

- 2026-12-25: no `.impl.min_access_size = 4` (rd.md idea). QEMU 9.2
  `access_with_adjusted_size` widens a byte write to a 4 byte write at the
  same, unaligned address with the unshifted value; it does no
  read-modify-write. The model merges the bytes itself.
- 2026-12-25: write-only `INT_CLR` and `INT_SET` (ESP32-S3) merge with 0, so
  a byte write clears or sets only bits of its byte.
- 2026-12-25: new firmware instead of a new command in the matrix firmware:
  emu#090 also changes the matrix files.

## Rejected approaches

- `.impl.min_access_size = 4`: see above.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
