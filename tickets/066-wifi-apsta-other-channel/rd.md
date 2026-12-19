# 066 - Wi-Fi: station cannot join when the own access point uses another channel

- Status: in-progress
- Difficulty: medium (channel change of a running access point, TX queue, tests)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 065)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/066-wifi-apsta-other-channel
- Merge into: dev
- Needs: none
- Related: 025, 065 (finding F5)
- Decision: none
- Version impact: Z

## Goal

Firmware in station and access point mode (`WIFI_MODE_APSTA`), own access
point on channel 1, joins a network on channel 6: always `StaDisconnected`,
reason 2 (`AUTH_EXPIRE`). With both on channel 6, or in station mode only, the
same join works. Repro (065, scratch test, 2026-12-19): `World` with one
`[[radio.ap]]` on channel 6 and one emulator node, `Start` with `mode` 3 and
`ap.channel` 1, then `Connect`.

Likely cause (by reading): the own access point queues its beacons for channel
1. The radio is on channel 6 for the join. `attempt` in
`bridge/src/wifi/world.rs` waits for a retune when the first frame of the queue
is for another channel, so the authentication behind the beacon is never sent.

Real chips: one radio. ESP-IDF v6.1.1, `wifi-driver/overview.rst`, "Station/AP
coexistence mode": the channel of the external access point has priority over
the channel of the own one.

## Requirements

- R1: The join works with the own access point on any channel 1 to 13.
- R2: While the station is connected, the own access point works on the channel
  of the link: beacons, probe responses, clients.
- R3: A frame for another channel never blocks frames for the tuned channel.

## Edge cases and errors

- Link ends (firmware, deauthentication, beacon timeout): channel of the own
  access point afterwards as ESP-IDF does it. Check, decide, record.
- Clients of the own access point at the channel change: decide and record.
- Scan while the own access point runs: results as today.

## Affected areas

- `bridge/src/wifi/world.rs`, `bridge/tests/wifi.rs`, `docs/wifi.md`.

## Out of scope

- Message layout between firmware and bridge.

## Decisions and assumptions

- 2026-12-19: found by 065.
