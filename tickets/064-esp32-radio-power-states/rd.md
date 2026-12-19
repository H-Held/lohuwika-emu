# 064 - ESP32 and ESP32-S3: radio states as `power` messages

- Status: in-progress
- Difficulty: hard (state of the simulated Wi-Fi driver per frame, times in the protocol)
- Task: none
- Requested by: Henry (answer to LoHuWiKa#106, 2026-12-17)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/064-esp32-radio-power-states
- Merge into: dev
- Needs: none
- Related: 025 (Wi-Fi), 028 (power states), LoHuWiKa#106, LoHuWiKa#172
- Decision: none
- Version impact: Y

## Goal

LoHuWiKa#106 adds the current of the radio (TX about 340 mA on the ESP32-S3). The
emulator does not report radio states yet ([docs/power.md](../../docs/power.md), Limits).
The simulated Wi-Fi driver (`bridge/src/wifi/`, 025) knows when a frame goes out and when
the radio listens.

## Requirements

- R1: `power` with `domain` `radio`: `tx` from the start to the end of every frame sent,
  with the air time of the frame at its rate; then back to the previous state.
- R2: `rx` while the station or access point is started and not sending; `off` before
  `esp_wifi_start` and after `esp_wifi_stop`.
- R3: Messages for `radio` only with `--radio` (Wi-Fi device present).
- R4: The `cpu` messages stay as before.

## Edge cases and errors

- Frames back to back: one `tx` without `rx` in between.
- Modem sleep of the station, if the driver has it: `off` between beacons (assumed).

## Affected areas

- `bridge/src/wifi/`, `bridge/src/qemu.rs`, `docs/power.md`, `docs/wifi.md`, `CHANGELOG.md`.

## Out of scope

- Bluetooth LE (027); currents (LoHuWiKa part); transmit power per frame.

## Decisions and assumptions

- 2026-12-17: from Henry's answer to LoHuWiKa#106 (option 1A, plus these tickets).
- 2026-12-17: states `off`, `rx`, `tx` as in LoHuWiKa DRAFT.md 9.14 (assumed).
