# 063 - Summary

Merged: 2026-12-25 into `dev`. Version impact: Y.

## Result

The `esp32s3` target runs `esp_light_sleep_start` and `esp_deep_sleep_start`,
with wake-up by timer, GPIO level or EXT1. It reports the `power` states
`light_sleep` and `deep_sleep`. Before, the firmware hung at the first light
sleep. The change is QEMU patch `qemu/patches/0020-esp32s3-sleep.patch`, with
example `examples/esp32s3/sleep` and tests in `cli/tests/esp32/sleep.rs`.
Users must run `sh scripts/build-qemu.sh` again.

## Decisions

- 2026-12-19: The patch number is 0020, because 0018 (053) and 0019 (052) were
  taken. On 2026-12-25 the patch was made again on top of 0018 and 0019, with
  one hunk at the end of `Esp32s3SocState`. 0021 and 0022 still apply.
- 2026-12-19: RC_SLOW in RTC_CNTL runs at 136 kHz instead of 150 kHz, because
  the calibration model reports 136 kHz (datasheet). Otherwise a timer sleep
  would be about 10 % short.
- 2026-12-19: The CPU runs `XTL_BUF_WAIT + CK8M_WAIT + 4` slow clock cycles
  after the wake-up condition, from the register the firmware writes. ESP-IDF
  subtracts this time from the sleep.
- 2026-12-19: Light sleep stops the system timer and the timer groups. ESP-IDF
  corrects `esp_timer` from the RTC time.
- 2026-12-19: The example uses `CONFIG_PM_SLP_IRAM_OPT=y`. C1 checks the
  second sleep, because ESP-IDF measures its wake-up time in the first.
- 2026-12-19: At a wake-up, core 1 starts 1 us after core 0, so the order does
  not depend on the vCPU loop.
- 2026-12-21: Henry answered A for the golden times
  (`decisions/closed/2026-12-19-063-power-trace-golden.md`).
- 2026-12-25: The times were measured after 053 and 052: messages 4 and 5 are
  0.94 ms later, and the run end stays at 65 ms.
- 2026-12-25: After 053, the first light sleep is 49495 us (1.01 % short). Its
  check became a gap test with ticket 091 (TC-063-2), not a looser limit.

## Tests

| Check | Result |
|---|---|
| C1 to C5 | the 8 tests of `sleep.rs` pass, and the gap test of 091 is ignored |
| firmware `sleep` on QEMU without `0020` | hangs at the first `esp_light_sleep_start` |
| 1 s light sleep | 5 ms wall time, 1 s idle: 34 ms |

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on f93387d | 702 passed, 0 failed, 3 ignored |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |

After f93387d only `tickets/` changed. Not run here: Windows, macOS.

## Test changes

- TC-063-1: messages 4 and 5 of `cli/tests/traces/esp32s3_power.power`
  (Henry's decision A).
- TC-063-2: the first-sleep check moved unchanged into
  `gap_first_light_sleep_lasts_the_set_time`, which is ignored (emu#091).
- Details: `docs/TEST_CHANGES.md`.

## Open points

- The Wi-Fi world does not turn the radio off in a deep sleep yet (073 can
  start now).
- 091: the first light sleep is 1 % short.

## Last complete PROGRESS.md

Commit ded8733.
