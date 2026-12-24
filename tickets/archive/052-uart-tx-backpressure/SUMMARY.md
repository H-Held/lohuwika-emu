# 052 - Summary

Merged: 2026-12-25 into `dev`. Version impact: Y.

## Result

The UART TX FIFO of `esp32` and `esp32s3` (128 bytes) now empties at the line
rate. The change is QEMU patch `qemu/patches/0019-uart-tx-fifo.patch`.
`printf` waits for room, as on the chip. Output of an ISR mixes in. Long output
no longer ends the session with `EMU015`, and firmware with the ESP-IDF log
level INFO boots. A start with much output takes longer: the ESP32-S3 boot now
takes about 51 ms, and the first `app_main` line comes at 62.4 ms. `upload` now
pauses 50 ms after a failed `SYNC`. Users must run `sh scripts/build-qemu.sh`
again.

## Decisions

- 2026-12-19: The bytes stay in the bridge queue. The UART model only shows its
  fill level (at most 128). Without the bridge nothing changes.
- 2026-12-19: If the firmware writes into a full FIFO, 1024 bytes are kept, then
  `EMU015` comes as before. The chip would lose bytes.
- 2026-12-19: `upload` pauses 50 ms after a failed SYNC (esptool
  `_connect_attempt`). The ROM listens to UART0 and UART1 in turn, 2 ms each.
  Our attempts came every 104.0 ms (26 cycles), so they all met the same phase.
- 2026-12-21: Henry answered A for the golden times
  (`decisions/closed/2026-12-19-053-power-trace-golden.md`, for 053 and 052).
- 2026-12-25: The times were measured again after the merge of 053. The run end
  is 65 ms, the 45 ms of 053 plus the same shift of about 19 ms. At 80 ms a
  fifth `*` message would come (70.26 ms).

## Rejected

- Changing the UART model for the failed SYNC: the ROM code itself drops the
  first bytes of a frame that starts before the switch to UART0.

## Tests

| Check | Result |
|---|---|
| C1 to C4, the four `gap_*` tests | pass, no longer ignored |
| C5 QEMU without `0019` | the eight tests of TC-052-1 and TC-052-2 fail (2026-12-19) |
| C6 assertions of the `gap_*` tests | unchanged, only `#[ignore]` removed |
| `sync_gets_through_at_every_phase_of_the_rom_listening_cycle` | fails without the pause |

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on 8c504b9 | 685 passed, 0 failed, 2 ignored |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |

After 8c504b9 only `tickets/` changed. Not run here: Windows, macOS.

## Test changes

- TC-052-1 to TC-052-3 (2026-12-19): gap tests, flood tests, runs 20 ms longer.
- TC-052-4: five boot times in `cli/tests/traces/esp32s3_power.power`, and run
  end 65 ms (Henry's decision A).
- TC-052-5: bug in the ESP32-S3 ADC test (emu#075). The 1300 ms run ended
  while a line was on the wire, and the cut line `2 3 2260 1` was read as 1 mV.
  Now only complete lines count. Expected values and tolerances are unchanged.
- Details: `docs/TEST_CHANGES.md`.

## Open points

- Next: 063 changes the same golden file. Measure its times again after this
  merge.

## Last complete PROGRESS.md

Commit PROG8c504b9.
