# 064 - Summary

Merged: 2026-12-19 into `dev`. Version impact: Y.

## Result

- `esp32`, `esp32s3` with `--radio` report `power` messages of `domain`
  `radio`: `off` from reset to `esp_wifi_start` and after `esp_wifi_stop`,
  `rx` while started and not sending, `tx` for the air time of every frame
  sent (also beacons, probe requests, ACKs) (R1, R2).
- Without `--radio` no `radio` message (R3). `cpu` messages unchanged, the
  reset state stays the first message (R4).
- Docs: `docs/power.md` (section Radio), `docs/wifi.md`.

## Decisions

- 2026-12-19: the state comes from the frames on the air in the Wi-Fi world
  (`World::take_radio_states`), not from driver calls: ACKs and beacons count.
- 2026-12-19: changes are sorted into the output queue of QEMU
  (`LineChild::insert_power`), so the engine gets one time order.
- 2026-12-19: no modem sleep: the simulated driver has none, the radio stays in
  `rx` between beacons. Written as a limit.
- 2026-12-19: no `detail` (transmit power is out of scope).

## Rejected approaches

- States from the firmware shim: it does not see ACKs and retries.

## Tests

Linux, dev QEMU. fmt, clippy, deny: ok.

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` on 79b4568 | 580 passed, 0 failed, 8 ignored |

- `eval.md`: C1 `one_udp_packet_at_1_mbit_is_one_tx_of_its_air_time`, C2
  `radio_states_of_a_station_follow_its_frames`, C3
  `without_radio_only_the_cpu_reports_power` (same firmware), C4 power tests of
  028 unchanged, pass.
- Positive: `radio_states_of_a_station_follow_its_frames` (every `tx` equals a
  frame of the radio trace to the ps), `radio_states_of_an_access_point_show_its_beacons`,
  `inserted_power_changes_keep_the_time_order`, `radio_states_come_as_power_messages`
  (firmware).
- Negative: no state before the start and after the stop (same tests),
  `without_radio_only_the_cpu_reports_power`.

## Test changes

None.

## Open points

- Frames back to back (one `tx`): the simulated MAC always leaves a gap (SIFS or
  DIFS), so no test has this case; the tests check that no two changes have
  the same time.
- Not run here: Windows, macOS.
- LoHuWiKa part (current per state): LoHuWiKa#106.

## Last complete PROGRESS.md

Commit 79b4568.
