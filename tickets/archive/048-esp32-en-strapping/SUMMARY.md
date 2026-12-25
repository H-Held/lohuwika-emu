# 048 - Summary

## Result

Target `esp32` has the pin `EN` and latches the strapping pins GPIO0, 2, 4, 5,
12, 15 at its rising edge and at time 0.

- `EN` low: cores stop, RAM cleared, outputs low. `EN` high: power-on reset.
- GPIO0 and GPIO2 low: ROM download mode (`boot:0x3`). GPIO0 high: flash boot
  (`boot:0x13`). GPIO15 low: no ROM log.
- GPIO12 high at the rising edge: `EMU050` (flash supply 1.8 V).

Patch `qemu/patches/0015-esp32-chip-enable-strapping.patch`. QEMU must be
built again (`sh scripts/build-qemu.sh`).

## Decisions

2026-12-19:

- GPIO4 is latched too: bit 2 of `GPIO_STRAP` (TRM).
- Default `GPIO_STRAP` 0x13 instead of 0x12: GPIO5 has a pull-up. Visible in
  the ROM log.
- GPIO12 high is an error, not a boot loop: the message names the reason.
  Efuses that fix the supply are not modelled.
- GPIO0 low with GPIO2 high is no error: the ROM decides.
- SDIO slave DMA (SLC) link registers read PARK (bit 31). The ROM polls
  `SLC_0TX_LINK` in download mode; with 0 it hung before its banner.
- `EN` high sets the RTC controller to its power-on state: the model keeps it
  in a device reset.

## Rejected approaches

- Other default strapping (UART only, 0x0f) to avoid the SLC poll: hides the
  hang, wrong pin levels.

## Tests

- New: `cli/tests/esp32/classic_en.rs`, 6 tests (negative: GPIO12 high). All
  pass in 2.7 s. The 5 tests written first all fail on the QEMU without
  `0015`; `gpio15_low_silences_the_rom_log` was not run there.
- New tests skip the client's 100 ms check after `stopped`; `classic.rs` keeps
  it for this target.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D
  warnings`, `cargo deny check`: ok.
- `cargo test --workspace --release --locked --no-fail-fast`: 567 passed, 0 failed, 9
  ignored (on c326318).
- Not run here: Windows, macOS.

## Test changes

TC-048-1, TC-048-2, TC-048-3: see [TEST_CHANGES](../../../docs/TEST_CHANGES.md).

## Open points

- No `--serial` and `upload` for `esp32` (not part of this ticket).
- Download over SDIO is not modelled.

## Version impact

Y. Last complete `PROGRESS.md`: c326318.
