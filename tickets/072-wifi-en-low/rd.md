# 072 - ESP32, ESP32-S3: EN low does not turn the simulated Wi-Fi off

- Status: in-progress
- Difficulty: medium (Wi-Fi world and QEMU adapter, time of the EN edge)
- Task: none
- Requested by: cleanup 071
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/072-wifi-en-low
- Merge into: dev
- Needs: none
- Related: 023, 048 (EN), 025 (Wi-Fi), 064 (radio states)
- Decision: none
- Version impact: Z

## Goal

`EN` low stops the chip, but the Wi-Fi world in the bridge gets no message: the
station stays connected, an own access point goes on with its beacons, the
`radio` state stays `rx`. Seen 2026-12-19 on `esp32s3` (`wifi_http`, `--radio`):
no `radio` message within 500 ms after `EN` low. A chip without power sends
nothing.

## Requirements

- R1: `EN` low at `t`: the radio of this node is off from `t` on. No frame
  starts after `t`, no `wifi` event for the firmware, `power` `radio`/`off` at
  `t` (when agreed).
- R2: Peers notice it as a loss of the link (no deauthentication frame), as
  with a board that loses power.
- R3: `EN` high: the firmware starts again and can join as after power-on.

## Edge cases and errors

- A frame on the air at `t`: assumed cut or finished, record the choice.
- `EN` low before `esp_wifi_start`: no change.

## Affected areas

- `bridge/src/wifi/world.rs`, `bridge/src/qemu.rs`, `bridge/tests/wifi.rs`,
  `cli/tests/esp32/wifi.rs`, `docs/wifi.md`, `CHANGELOG.md`.

## Out of scope

- A chip reset by the firmware: ends the session (`EMU010`).
