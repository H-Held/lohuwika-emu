# 098 - Progress

Updated: 2026-12-25 11:05 UTC

## State

Fix written in `qemu/patches/0028-esp32-gpspi2-master.patch`: `gpspi_read`
and `gpspi_write` take the byte offset in the register; writes merge the
bytes with `deposit32`, reads use `extract32`. Test firmware
`examples/esp32-spi-bytes` (image `spi_bytes`), tests
`cli/tests/esp32/spi_bytes.rs`.

## Next step

Merge dev, full run under the machine lock, merge into dev.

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
| `cargo test --release --locked -p lohuwika-emu --test esp32 spi`, QEMU with the fix | `ok. 6 passed; 0 failed` |
| `... --test esp32 spi_bytes`, shared QEMU of `dev` (before the fix, C3) | 2 failed: `left: ["bytes 000000a5 a5 a5 0000beef beef beef", "sent 000000a5"]` |
| fmt, clippy `-D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok`; hygiene 24 passed |

## Test changes

None.

## Open problems
