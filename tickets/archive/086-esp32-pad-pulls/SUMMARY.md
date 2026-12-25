# 086 - Summary

- Result: done. An input pad that the engine has not driven reads 1 with the
  internal pull-up on, on every matrix pad with `pull-up`, both chips. QEMU
  patch `qemu/patches/0024-esp32-pad-pulls.patch`: ESP32-S3 IO_MUX mapped to
  the GPIO model; ESP32 RTC pads take the pull-up from the RTC IO `RUE` bits.
  Gap tests `esp32_gap_086`, `esp32s3_gap_086` run without `#[ignore]`.
  `matrix: esp32: 375 cells, 162 pass, 188 ignored, 25 not run`;
  `matrix: esp32s3: 545 cells, 335 pass, 180 ignored, 30 not run`.
- Merged into: dev
- Version impact: Z (bug fix)
- Last complete progress: commit `a9525f0`, `tickets/086-esp32-pad-pulls/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | Patch number 0024 | 0023 belongs to emu#091 (merged first); 0024 applies with and without 0023 |
| 2026-12-25 | ESP32-S3 IO_MUX: register 0 `PIN_CTRL`, register n + 1 GPIOn, all 49 pads | ESP-IDF `io_mux_reg.h`; before, IO_MUX was unmapped and the pull bits never arrived |
| 2026-12-25 | ESP32 RTC pads (GPIO0, 2, 4, 12 to 15, 25 to 27, 32 to 39): pull-up only from RTC IO, IO_MUX pull ignored there | ESP-IDF `gpio.c`: on the ESP32 these pads set their pulls through RTC IO |
| 2026-12-25 | RTC IO registers live in the GPIO model (region 2), keep what is written, reset with it | Small change; the real RTC IO resets only with the RTC domain (no ESP32 deep sleep model yet) |
| 2026-12-25 | Pull-up and pull-down both on: reads 1 | rd.md edge case (assumed); not testable with the matrix firmware commands |
| 2026-12-25 | `fixed()` in `matrix.rs` keeps the closed cells for the gap tests; a gap run with no cell fails | Gap test bodies unchanged and not empty (rd.md R3) |

## Rejected approaches

- Gap tests over an empty cell list: would always pass.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `cd3dae4`, `dev` 685dcdd merged, QEMU 0001 to 0024) | exit 0; summed 747 passed, 0 failed, 9 ignored (`esp32`: `ok. 202 passed; 0 failed; 9 ignored`) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix -- --nocapture` | `ok. 25 passed; 0 failed; 7 ignored`; count lines above |
| `... gap_086` with the QEMU of `dev` before 086 | both fail: `'0 pull-up': answer 'ok 0', expected 'ok 1'` (12 `esp32`, 45 `esp32s3` cells): C1, C4 |
| `the_pull_up_cells_of_086_run` (fast) | C3: no `pull-up` gap left; negative: ESP32 GPIO5, GPIO1 not in emu#086 |
| `cargo fmt --check`, clippy `-D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok`; hygiene 24 passed |

C2 (host drives 0, pull-up on, reads 0): `check()` of every `pull-up` cell.
Required test `matrix -- --include-ignored`: the 086 tests are no longer
ignored and pass in the full run; the remaining ignored tests are the gaps
087 to 090 and fail as intended.

## Test changes

- TC-086-1: `#[ignore]` of the two gap tests removed, `pull_up_today` removed
  (rd.md R3), `gap()` no longer lists the `pull-up` cells.
- TC-086-2: `cli/tests/esp32/bank1.rs` expects `IN1=00011811` instead of
  `IN1=00010010`: GPIO32, GPIO43, GPIO44 have their pull-up on and are not
  driven (ESP32-S3 datasheet "After Reset": IE, WPU).

## Open points

- At load 17, 5 NVS and flash tests timed out (`wall limit 10s`) in an
  affected run; all pass alone and in the full run.
- `pull-down` alone still reads the same as no pull (0); a pad with a default
  external level is not modelled.
- The shared QEMU must be rebuilt with patch 0024 (coordinator).
