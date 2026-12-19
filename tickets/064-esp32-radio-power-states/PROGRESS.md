# 064 - Progress

Updated: 2026-12-19 19:00 UTC

## State

Code, simulation tests, docs done. CLI tests written, not run yet (QEMU build
is in use by the full run of 052).

## Next step

Run `cargo test -p lohuwika-emu --release --test esp32 -- wifi::`, then lints and
the full run.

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
