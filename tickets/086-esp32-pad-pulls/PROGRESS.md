# 086 - Progress

Updated: 2026-12-25 05:25 UTC

## State

QEMU patch `0024-esp32-pad-pulls.patch` done and built in the ticket's own
downloads tree. Gap tests of 086 run without `#[ignore]` and pass
(TC-086-1). Next: full run and merge.

## Next step

Full run under the machine lock, then merge into `dev`.

## Decisions and assumptions

- 2026-12-25: patch number 0024, because emu#091 uses 0023 on its branch.
  0024 applies with and without 0023.
- 2026-12-25: ESP32-S3: IO_MUX mapped to the GPIO model (register 0
  `PIN_CTRL`, register n + 1 GPIOn); before it was unmapped, so the pull bits
  never arrived.
- 2026-12-25: ESP32 RTC pads take the pull-up from RTC IO `RUE` bits only
  (ESP-IDF gpio.c: on the ESP32 RTC pads set their pulls through RTC IO).
  RTC IO lives in the GPIO model as region 2 and resets with it.
- 2026-12-25: pull-up and pull-down both on read 1 (rd.md edge case).
- 2026-12-25: gap tests keep their body; `fixed()` names the closed cells
  so `Mode::Gap("emu#086")` still finds them; a gap run without cells
  fails.

## Rejected approaches

- Gap test with an empty cell list: would always pass.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix -- --nocapture` | `ok. 25 passed; 0 failed; 7 ignored`; `matrix: esp32: 375 cells, 162 pass, 188 ignored, 25 not run`; `matrix: esp32s3: 545 cells, 335 pass, 180 ignored, 30 not run` |
| `... gap_086` with the QEMU of `dev` | both fail: `'0 pull-up': answer 'ok 0', expected 'ok 1'` (12 esp32, 45 esp32s3 cells) |

## Test changes

TC-086-1: `#[ignore]` of `esp32_gap_086`, `esp32s3_gap_086` removed,
`pull_up_today` removed (rd.md R3).

TC-086-2: `cli/tests/esp32/bank1.rs` expects `IN1=00011811` instead of
`IN1=00010010`: GPIO32, GPIO43, GPIO44 have their IO_MUX pull-up on and are
not driven (datasheet "After Reset": IE, WPU).

## Open problems

- `--test esp32 -- --skip speed_slow --test-threads=2` at load 17: 5 NVS and
  flash tests `Timeout during advance (wall limit 10s)`; all 5 pass alone at
  load 7 (load, not this change).
