# 063 - ESP32-S3: light sleep and deep sleep run and are reported as `power`

- Status: in-progress
- Difficulty: expert (RTC_CNTL sleep and wake-up in Espressif QEMU, timer and GPIO wake-up sources)
- Task: none
- Requested by: Henry (answer to LoHuWiKa#106, 2026-12-17)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/063-esp32s3-light-sleep
- Merge into: dev
- Needs: none
- Related: 028 (power states), LoHuWiKa#106 (supply current per state), LoHuWiKa#172 (example on real firmware)
- Decision: none
- Version impact: Y

## Goal

LoHuWiKa#106 checks the supply current of an ESP32-S3 in light sleep. Today
firmware that calls `esp_light_sleep_start` or `esp_deep_sleep_start` hangs or does not
sleep: Espressif QEMU models no RTC_CNTL sleep ([docs/power.md](../../docs/power.md),
Limits). Henry wants the real firmware to show the sleep.

## Requirements

- R1: `esp_light_sleep_start` with timer wake-up: the firmware sleeps for the set time and
  goes on after the call, as on the chip.
- R2: Light sleep with GPIO wake-up: an input `edge` of the engine on the wake-up pin ends
  the sleep.
- R3: `power` message `cpu`/`light_sleep` at the start of the sleep, `cpu`/`active` with
  `clock_hz` at the wake-up.
- R4: `esp_deep_sleep_start` with timer wake-up: `cpu`/`deep_sleep`, then a restart with
  wake-up cause timer, as on the chip; RTC memory kept.
- R5: Run time of the emulator in sleep: not slower than idle (WAITI).

## Edge cases and errors

- Sleep without a wake-up source: `cpu`/`light_sleep` or `deep_sleep` until the end of the
  run, no error.
- Engine without capability `power`: sleep works, no message.

## Affected areas

- QEMU patches of the ESP32-S3 target (RTC_CNTL), `bridge/src/qemu.rs`, `docs/power.md`,
  example firmware, `CHANGELOG.md`.

## Out of scope

- ESP32 (classic); ULP co-processor; currents (they are in the LoHuWiKa part).

## Decisions and assumptions

- 2026-12-17: from Henry's answer to LoHuWiKa#106 (option 1A, plus these tickets).
- 2026-12-17: state names `light_sleep` and `deep_sleep` as in LoHuWiKa DRAFT.md 9.14
  (assumed).
