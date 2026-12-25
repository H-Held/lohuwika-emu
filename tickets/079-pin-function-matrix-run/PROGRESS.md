# 079 - Progress

Updated: 2026-12-25 01:40 UTC

## State

Firmware, host test, gap tests, docs done; gap tickets 086 to 090 on `dev`
(`e7ff2f2`). All matrix tests green; next: full run and merge.

## Next step

Full run with the lock of the machine, SUMMARY, archive, merge.

## Decisions and assumptions

- 2026-12-25: sessions per chip by pin mode (`out`, `in`, `adc`), because a
  pin has one mode per session. The console pins run in own sessions with
  UART0 moved through the GPIO matrix (select pin high before the boot).
- 2026-12-25: command format in `docs/esp32-matrix-run.md`, not in a
  `contract.md` of the ticket (one place, kept after archiving).
- 2026-12-25: not run also holds `spi-mem`, `psram`, `octal-psram`
  (attributes, docs/chip-matrix.md); `input-only` runs as `err not-allowed`.
- 2026-12-25: ESP32 GPIO1 and GPIO3: every cell is gap emu#090 (UART0 cannot
  move on the ESP32 emulator).
- 2026-12-25: time class `speed_medium` for all QEMU tests (measured below).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix` | `ok. 13 passed; 0 failed; 9 ignored` (60 s, parallel) |
| same `-- --ignored` | 9 gap tests fail, as expected |
| times (median of 3) | every cell esp32 14.6 s, esp32s3 19.6 s; random 6.5 s, 4.8 s; today 2.9 to 4.7 s |
| C4: output level inverted in the firmware (temporary) | `esp32s3: GPIO0 output: '0 output 0': level 1 after the command, expected 0: ...`, 45 cells fail |
| C7, C8: `LOHUWIKA_EMU_MATRIX_SEED=7` twice, 8 once | same sequence twice, another for 8, all pass |

## Test changes

None.

## Open problems

- The 2 s wall limit per cell (rd.md) may fail on a heavily loaded machine.
