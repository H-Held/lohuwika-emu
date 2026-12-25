# 091 - Summary

Merged: 2026-12-25 into `dev`. Version impact: Z.

## Result

The first light sleep of `examples/esp32s3/sleep` (50 ms, timer) lasts
49628 us in esp_timer (0.74 % short), before 49495 us (1.01 %). The next
sleeps last 49995 us, before 49863 us. The gap test
`gap_first_light_sleep_lasts_the_set_time` runs without `#[ignore]`, with its
check and 1 % unchanged. The change is QEMU patch
`qemu/patches/0023-esp32s3-light-sleep-wake-time.patch`: after a light sleep
the CPU starts 133 us after the clock wait. Users must run
`sh scripts/build-qemu.sh` again.

## Decisions

- 2026-12-25: ESP-IDF v6.1.1 uses 382 us (`DEFAULT_SLEEP_OUT_OVERHEAD_US`) and
  133 us (`DEFAULT_HARDWARE_OUT_OVERHEAD_US`) for the ESP32-S3. `rd.md` named
  318 and 56 us, the values of the ESP32-C6 and C5.
- 2026-12-25: a probe firmware printed ESP-IDF's `s_config` on dev QEMU: the
  first sleep subtracts 823 us (133 + 382 + 309 us clock wait), the second
  458 us; the measured wake-up code took 17 us. So every sleep lacked the
  133 us, and the first sleep also the 382 us of code that QEMU runs in about
  10 us.
- 2026-12-25: the 133 us are hardware time between the clock wait and the CPU
  start, as ESP-IDF describes them ("hardware state switching time of the rtc
  main state machine"). Only light sleep; deep sleep is out of scope.
- 2026-12-25: the 382 us rest stays: it is instruction timing (emu#056).
  Documented in `docs/power.md`.
- 2026-12-25: patch number 0023, the next free one on `dev`.

## Rejected approaches

- BBPLL calibration time (`BBPLL_CAL_DONE` late): after the wake-up ESP-IDF
  does not calibrate the PLL again, so the sleep did not change.

## Tests

| Check | Result |
|---|---|
| C1 gap test | passes: 49628 us |
| C2 diff of `sleep.rs` | only `#[ignore]` removed and one comment line; TC-091-1 changes another test |
| C3 `light_sleep_with_timer_lasts_the_set_time` | passes: 49995 us |
| C4 copy with 100 ms timer | gap test fails: 99625 us |
| dev QEMU without `0023` | gap test fails (49495 us), GPIO wake-up test fails (309 us) |

| Command | Result |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- sleep::` | 9 passed; 0 failed; 0 ignored |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on 8e582e5 | 745 passed; 0 failed; 11 ignored (37 test binaries; QEMU with 0001 to 0023 and the hooks of 073) |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |

After 8e582e5 only `tickets/` changed. Not run here: Windows, macOS.

## Test changes

- TC-091-1: `gpio_level_ends_a_light_sleep` expects the CPU 433 to 453 us after
  the edge (was 300 to 320 us): 309 + 133 us.
- TC-063-2: skip removed ("Skip removed by" in `docs/TEST_CHANGES.md`).

## Open points

- emu#094: after a light sleep the firmware runs at 80 MHz instead of 160 MHz
  (clock registers read their reset values).
- The first light sleep stays 0.74 % short until emu#056.

## Last complete PROGRESS.md

Commit 1993d9d.
