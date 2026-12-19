# 052 - Progress

Updated: 2026-12-19 17:15 UTC

## State

Core (`lohuwika_emu_uart_tx_waiting`, `_tx_busy`, `_tx_handler`), QEMU patch
`0019` and core tests written. The core was checked with the C test host
alone. QEMU with the patch is not built yet.

## Next step

Build QEMU, run the four `gap_*` tests of R1 without `#[ignore]`, then all
ESP32 tests. Expect changed boot times: the ROM banner waits for the line.

## Decisions and assumptions

- 2026-12-19: the bytes stay in the bridge queue, the UART model only shows
  its fill level (at most 128). Without the bridge nothing changes.
- 2026-12-19: firmware that writes into a full FIFO: 1024 bytes are kept, then
  `EMU015` as before. The chip would lose bytes.

## Test changes

None yet. Expected: the negative tests that state `EMU015` for `flood 3000`
and for the boot log.

## Open problems

- The recorded power trace of the ESP32-S3 may change its times again (053
  waits for Henry's answer on that file).
