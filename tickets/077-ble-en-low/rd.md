# 077 - ESP32, ESP32-S3: EN low during a Bluetooth LE frame leaves the radio state at tx

- Status: in-progress
- Difficulty: easy (one list in the radio world)
- Task: none
- Requested by: cleanup 076
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/077-ble-en-low
- Merge into: dev
- Needs: none
- Related: 072 (EN and Wi-Fi), 027 (Bluetooth LE), 064 (radio states)
- Decision: none
- Version impact: Z

## Goal

`World::power_off` drops the frames of the node from `air` (Wi-Fi), not from
`ble_air`. `EN` low while the chip sends a Bluetooth LE frame: the `radio` state
stays `tx` to the end of the frame. Seen 2026-12-20 at library level: advertising
frame from 0 us, `power_off` at 50 us, `off` only at 376 us. emu#072 R1 wants
`off` at the time of the edge, as Wi-Fi does it.

## Requirements

- R1: `EN` low at `t` during a Bluetooth LE frame: `radio`/`off` at `t`.
- R2: No frame of this node starts after `t`. The frame on the air still
  arrives, as decided in 072.

## Edge cases and errors

- `EN` low between two frames, or without open controller: as today.

## Affected areas

- `bridge/src/wifi/world.rs`, `bridge/tests/ble.rs`, `CHANGELOG.md`.

## Out of scope

- Cut frames in the medium.
