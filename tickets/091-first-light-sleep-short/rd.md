# 091 - ESP32-S3: the first light sleep with timer wake-up is 1 % short

- Status: in-progress
- Difficulty: hard (wake-up timing of the chip, QEMU patch 0020 or instruction timing)
- Task: none
- Requested by: emu#063 (gap found at the merge, 2026-12-25)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/091-first-light-sleep-short
- Merge into: dev
- Needs: 063 (sleep model and gap test on `dev`)
- Related: 063, 053, 056
- Decision: none
- Version impact: Z

## Goal

`examples/esp32s3/sleep` sleeps 50 ms twice with timer wake-up. esp_timer
sees 49495 us in the first sleep (1.01 % short) and 49863 us in the second.
In the first sleep, ESP-IDF v6.1.1 (`components/esp_hw_support/sleep_modes.c`)
subtracts the wake-up time of a real chip: `DEFAULT_SLEEP_OUT_OVERHEAD_US`
(318 us) and `DEFAULT_HARDWARE_OUT_OVERHEAD_US` (56 us). The emulator runs
the wake-up code faster than the chip, so the CPU wakes early. In the second
sleep, ESP-IDF uses the wake-up time it measured with CCOUNT. Before emu#053,
CCOUNT ran 6 times too slowly and hid the error.

## Requirements

- R1: The ignored test `gap_first_light_sleep_lasts_the_set_time` in
  `cli/tests/esp32/sleep.rs` passes without `#[ignore]`: the first sleep
  lasts 50 ms within 1 %, measured with esp_timer.
- R2: The second sleep and the `power` states stay within 1 %
  (`light_sleep_with_timer_lasts_the_set_time`).

## Edge cases and errors

- A fix in the instruction timing belongs to emu#056 (decision A: only
  documented error bounds). Then document the error bound instead and keep
  the gap test ignored, with the reason.

## Affected areas

- `qemu/patches/0020-esp32s3-sleep.patch`, `cli/tests/esp32/sleep.rs`, `docs/power.md`

## Out of scope

- Deep sleep, ESP32 (classic).

## Decisions and assumptions

- 2026-12-25: the gap test keeps the check and the 1 % of emu#063 C1
  unchanged (TC-063-2 only moved it).
