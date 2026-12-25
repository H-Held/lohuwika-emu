# 096 - Summary

Merged: 2026-12-25 into `dev`. Version impact: none.

## Result

Review of 091, 086, 087, 088, 089 and of 080, 092, 056, 085, 070, 073
(merged while cleanup 093 ran). Findings with file, kind and result:
[docs/reviews/2026-12-25-096-cleanup.md](../../../docs/reviews/2026-12-25-096-cleanup.md).
33 findings: 8 fixed (F1 to F4 in `cli/tests/esp32/memory_matrix.rs`, F5
in `cli/tests/avr/pwm.rs`, F8 in `bridge/src/wifi/world.rs`, F9 in
`cli/tests/esp32/sleep.rs`, F10 a comment in `qemu/hooks/lohuwika_emu_cpu.c`),
F13 (F12 of cleanup 093) fixed earlier by emu#087, 4 bugs, 20 kept with
reason. No behaviour change.

New bug tickets: [097](../../097-esp32-i2c-nack-without-ack-check/rd.md)
(I2C model of 0027: write after an address NACK without ack check, empty
wire levels, ESP32 stop hold mask), [098](../../098-esp32-gpspi-sub-word-access/rd.md)
(SPI2 model of 0028: 8 and 16 bit register access).

## Decisions

- 2026-12-25: QEMU patches read, not refactored (Q2, Q7 to Q15): 090 locks
  `qemu/patches/`, and a rebuild of the shared QEMU for duplication alone is
  not worth it. The wire player of 0027 and 0028 (Q7) should be shared with
  the next functional change of these models.
- 2026-12-25: F9 done in `cli/tests/esp32/sleep.rs` although 094 changes the
  file on its branch: 094 is blocked, not locked; its hunks are elsewhere.
- 2026-12-25: no `CHANGELOG.md` entry, as in cleanup 093: no user-visible
  change, and `CHANGELOG.md` is in the areas of 018.
- 2026-12-25: F10 is a comment in a QEMU hook: no rebuild needed.
- 2026-12-25: `simavr/bridge.c` not changed (F12): the AVR bridge program in
  the shared downloads would need a rebuild for 6 lines.
- 2026-12-25: benchmark of F8 (light sleep and wake-up path, 7 samples of 10
  runs, old and new in turns, load 10.4): median 8.626 ms before, 8.682 ms
  after. No performance change, no claim.

## Rejected approaches

- Refactor of the QEMU wire players now: needs a QEMU rebuild and touches
  the patch area locked by 090.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run on `42c1ceb`, dev `fbe9f28` plus tickets 097, 098 merged) | exit 0; summed 760 passed, 0 failed, 3 ignored (37 binaries; `esp32` `ok. 215 passed; 0 failed; 3 ignored`) |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | all ok (also after the docs fix `docs: cleanup 096 benchmark time in UTC`) |
| affected: `-p lohuwika-emu-bridge --test wifi`, `--lib`; `-p lohuwika-emu --test avr -- pwm`; `--test esp32 -- sleep:: memory_matrix::model memory_matrix::speed_medium` | 35, 140, 10, 16 passed; 0 failed |

eval.md: C1 findings table in the review. C2 every changed file has a
finding. C3 above. C4 no error text changed (the negative tests of the 11
tickets pass in the full run). C5 bugs only in 097, 098. C6, C7 no test
merged or removed, no expected value changed. C8 no file of 090 or 018
changed.

After `42c1ceb` only `tickets/` and one time in the review doc changed.

## Test changes

None.

## Open points

- F7: `every_mode_without_pwm_has_the_datasheet_waveform` checks the
  absence of `pwm` only on PB1 and PD3; a stricter check is a test change.
- Q7: shared wire player and `signal_wave` chain for the QEMU models.
- Skipped files for the next cleanup: see the review.
- The shared QEMU does not need a rebuild for this ticket.

## Last complete PROGRESS.md

Commit 351db67.
