# 051 - Summary

## Result

A flash erase takes the typical time of the chip on `esp32` and `esp32s3`.
Sector erase: 45.1 ms (ESP32), 45.2 ms (S3); before: about 0.1 ms.

- 4 KiB 45 ms, 32 KiB 120 ms, 150 ms per 64 KiB.
- The flash reports busy (status bit 0). Other commands than status read and
  reset are ignored meanwhile.
- `EN` low ends the erase.

Patch `qemu/patches/0016-flash-erase-time.patch`. QEMU must be built again
(`sh scripts/build-qemu.sh`).

## Decisions

2026-12-19:

- Typical times (W25Q, GD25Q), not maximum times: the normal case counts for
  NVS and OTA. Aging is not modelled.
- Only erases take time. Page program is not part of this ticket.
- Content is 0xFF from the start of the erase. A power loss leaves no
  half-erased sector.

## Tests

- `gap_sector_erase_takes_real_time`: runs now, 45 to 47 ms. Fails without
  patch `0016` (74 us).
- `en_reset_during_an_erase_boots_again` (negative): `EN` low during the
  second erase, the chip boots, erases work. Limit: it passes also with a
  QEMU that keeps the busy time over the reset, because ROM and bootloader
  read through the cache model.
- `end_of_simulation_during_the_erase_is_emu053` (negative, new): the
  simulation ends while the ROM erases.
- Three complete uploads take 63 to 69 s now (before about 30 s): class slow.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D
  warnings`, `cargo deny check`: ok.
- `cargo test --workspace --release --locked --no-fail-fast`: 570 passed, 0 failed, 8
  ignored (on 0dd3c91).
- Not run here: Windows, macOS.

## Test changes

TC-051-1, TC-051-2, TC-051-3: see [TEST_CHANGES](../../../docs/TEST_CHANGES.md).

## Open points

- Host time: the ROM polls the busy flash, about 30 s more per upload of 57
  sectors.
- Page program takes no extra time (real: typ. below 1 ms per page).

## Version impact

Y. Last complete `PROGRESS.md`: 0dd3c91.
