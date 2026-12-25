# 073 - ESP32-S3: light and deep sleep do not turn the simulated Wi-Fi off

- Status: in-progress
- Difficulty: medium (sleep state from QEMU to the Wi-Fi world, without `power` too)
- Task: none
- Requested by: emu#063
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/073-wifi-sleep
- Merge into: dev
- Needs: 063
- Related: 072 (`EN` low), 064 (radio states)
- Decision: none
- Version impact: Z

## Goal

A sleeping chip sends nothing. With `--radio` the Wi-Fi world gets no message
about a sleep (emu#063): the station stays connected, an own access point goes
on with its beacons. Read from the code on 2026-12-19, not measured.

## Requirements

- R1: Deep sleep at `t`: as `EN` low in 072 (`World::power_off`): radio off at
  `t`, no frame after `t`, no deauthentication.
- R2: Light sleep without Wi-Fi wake-up: the radio sends and receives nothing
  until the wake-up. What the firmware sees after it: as on the chip, record
  the source.
- R3: Works also when the engine did not agree `power`.

## Affected areas

- `bridge/src/qemu.rs`, `bridge/src/wifi/world.rs`, `qemu/`, tests,
  `docs/wifi.md`, `CHANGELOG.md`.

## Out of scope

- Wi-Fi as a wake-up source, modem sleep.
