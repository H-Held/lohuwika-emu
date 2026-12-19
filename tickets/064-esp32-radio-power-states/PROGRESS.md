# 064 - Progress

Updated: 2026-12-19 19:00 UTC

## State

Code, docs and all tests of `eval.md` done: C1
`one_udp_packet_at_1_mbit_is_one_tx_of_its_air_time`, C2
`radio_states_of_a_station_follow_its_frames`, C3
`without_radio_only_the_cpu_reports_power`, C4 the tests of 028. Full run
pending.

## Next step

Full run, `SUMMARY.md`, merge, then the cleanup ticket (5th ticket since 069).

## Decisions and assumptions

- 2026-12-19: the state comes from the frames on the air in the Wi-Fi world,
  not from the driver calls: ACKs and beacons count too.
- 2026-12-19: changes go into the output queue of QEMU sorted by time, so the
  engine gets one time order.
- 2026-12-19: no modem sleep, the simulated driver has none. Written in
  `docs/power.md`.

## Test changes

None.

## Open problems

None.
