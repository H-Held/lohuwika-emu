# 098 - ESP32, ESP32-S3: 8 and 16 bit access to the SPI2 registers

- Status: in-progress
- Difficulty: easy (QEMU SPI2 model, test firmware)
- Task: none
- Requested by: cleanup emu#096 (review of emu#089, 2026-12-25)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/098-esp32-gpspi-sub-word-access
- Merge into: dev
- Needs: none
- Related: 089, 096
- Decision: none
- Version impact: Z

## Goal

The SPI2 (GPSPI2) model of emu#089 (`hw/misc/lohuwika_esp32_gpspi.c` in
`qemu/patches/0028-esp32-gpspi2-master.patch`) sets no `.impl` or `.valid`
access sizes in `gpspi_ops`. QEMU then passes 8 and 16 bit accesses as they
are: `gpspi_write` stores `s->regs[addr / 4] = v`, so a byte write to
`W0 + 1` overwrites the whole word with an unshifted value. Reads of a byte
or half word are not shifted either. On the chip each byte of the data
buffer `W0` to `W15` can be written alone. ESP-IDF's HAL writes 32 bit
words, so ESP-IDF drivers do not hit this; firmware that copies bytes into
the buffer does.

## Requirements

- R1: An 8 or 16 bit write changes only its bytes of the register; a read
  of that size returns its bytes.
- R2: 32 bit access stays as today; the command register keeps its rules
  (`USR`, `UPDATE`).

## Edge cases and errors

- Byte write to the command register (`USR` bit in byte 3 on the ESP32-S3).

## Affected areas

- `qemu/patches/` (0028 or a new patch), a test firmware, `cli/tests/esp32/`.

## Out of scope

- DMA, other SPI modes (emu#089 open points).

## Decisions and assumptions

- 2026-12-25: found in cleanup emu#096 by reading the patch (finding Q6 in
  `docs/reviews/2026-12-25-096-cleanup.md`). The usual fix is
  `.impl.min_access_size = 4` in `gpspi_ops`, so QEMU merges smaller
  accesses.
