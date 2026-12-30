# 098 - Summary

- Result: done. 8 and 16 bit reads and writes of the SPI2 (GPSPI2) registers
  take their bytes of the register on both chips; a write keeps the other
  bytes. `gpspi_read` and `gpspi_write` in
  `qemu/patches/0028-esp32-gpspi2-master.patch` use the byte offset
  (`extract32`, `deposit32`); `gpspi_ops` sets `.valid` and `.impl` to 1 to 4
  bytes. 32 bit access is unchanged. Test firmware `examples/esp32-spi-bytes`
  (image `spi_bytes`), tests `cli/tests/esp32/spi_bytes.rs`.
- Merged into: dev
- Version impact: Z (bug fix)
- Last complete progress: commit `426f6e9`, `tickets/098-esp32-gpspi-sub-word-access/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | No `.impl.min_access_size = 4` (rd.md idea); the model merges the bytes itself | QEMU 9.2 `access_with_adjusted_size` widens a byte write to a 4 byte write at the same unaligned address with the unshifted value; no read-modify-write |
| 2026-12-25 | Write-only `INT_CLR` and `INT_SET` (ESP32-S3) merge with 0 | A byte write clears or sets only bits of its byte |
| 2026-12-25 | New firmware, not a new command of the matrix firmware | emu#090 changed the matrix files at the same time |
| 2026-12-25 | Edge case `USR` in byte 3 (ESP32-S3): the firmware starts its transfer with byte writes to `SPI_CMD` (S3: `UPDATE` in byte 2, then `USR` in byte 3; ESP32: `USR` in byte 2) | C2 then also checks the command register rules for byte writes |

## Rejected approaches

- `.impl.min_access_size = 4`: see above.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `2668421`, dev with 090; private QEMU 0001 to 0025, 0027 to 0029 with this fix) | summed 765 passed, 0 failed, 2 ignored; `esp32.rs`: `ok. 220 passed; 0 failed; 2 ignored` |
| `cargo test --release --locked -p lohuwika-emu --test esp32 spi` (commit `426f6e9`, QEMU with the fix) | `ok. 6 passed; 0 failed` (C1, C2, C4) |
| `... --test esp32 spi_bytes` with the QEMU of `dev` before the fix (C3) | 2 failed: `left: ["bytes 000000a5 a5 a5 0000beef beef beef", "sent 000000a5"]` |
| `cargo fmt --check`, clippy `-D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok`; hygiene 24 passed |

C1: `bytes 1122a544 a5 11 beef3344 3344 beef` (byte write at `W0 + 1`,
byte reads at +1 and +3, half-word write at `W1 + 2`, half-word reads at +0
and +2). C2: MOSI shows the driver's 0x0f, then 0x44 (LSB of `W0`), not
0xa5. Both tests are `speed_medium` (about 40 s each with QEMU boot).

## Test changes

None.

## Open points

- The shared QEMU must be rebuilt with the new 0028 (coordinator), and
  `sh scripts/build-examples-esp32.sh` gives `spi_bytes.bin` (already built
  into the shared `downloads/examples/<chip>/`).
- Unaligned 16 bit accesses (e.g. at `W0 + 1`) are refused by QEMU
  (`.valid.unaligned` false); the chip behaviour there is not checked.
