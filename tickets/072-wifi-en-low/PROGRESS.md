# 072 - Progress

Updated: 2026-12-19 19:45 UTC

## State

`World::power_off`, called by the QEMU adapter at the falling edge of `EN`.
Simulation tests pass. Firmware test written, not run yet (QEMU is in use by
the full run of 071).

## Next step

Run `cargo test -p lohuwika-emu --release --test esp32 -- wifi::`, merge `dev`,
full run, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-19: a frame on the air at `t` still arrives: the medium has no cut
  frames. The state is `off` at `t` all the same.
- 2026-12-19: the sequence number of the radio goes on after a restart, so the
  duplicate filter of a peer drops nothing.

## Tests

- With a `power_off` that keeps timers and queue the new tests fail.

## Test changes

None. `serve_with` also maps `EN` as `in`; asserts unchanged.

## Open problems

None.
