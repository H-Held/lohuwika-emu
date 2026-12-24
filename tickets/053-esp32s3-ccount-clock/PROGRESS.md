# 053 - Progress

Updated: 2026-12-19 17:00 UTC

## State

QEMU patch `0018`, tests and docs done. Merge waits for Henry's answer:
`decisions/open/2026-12-19-053-power-trace-golden.md` (on `dev`).

## Next step

After answer A: change the five times in `cli/tests/traces/esp32s3_power.power`
and the run end in `power_states_of_waiti_and_clock` to 45 ms (own commit,
`Test-Change: TC-053-3`), full run, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-19: one clock for both cores, as the ESP32 machine. Source: the CPU
  clock kept for the power messages (emu#028).
- 2026-12-19: 40 MHz after a reset (crystal), although the power message at
  time 0 says 80 MHz. With 80 MHz the ROM needed 5 more SYNC attempts in
  download mode (upload 416 ms longer). With 40 MHz the upload steps have the
  same times as before.
- 2026-12-19: instruction timing stays (`-icount shift=2`); that is emu#056.

## Test changes

- TC-053-1, TC-053-2, TC-053-3: see `docs/TEST_CHANGES.md`. TC-053-3: golden
  times per Henry's answer A (2026-12-21), measured again on 2026-12-24 after
  merging `dev` (patches 0021, 0022): same five times as on 2026-12-19.

## Open problems

- `power_states_of_waiti_and_clock` fails until the decision: golden times.
- The power message at time 0 says 80 MHz (emu#028), the chip starts at the
  crystal.

## Full run

- 2026-12-19, on 4c444db: `cargo test --workspace --release --locked
  --no-fail-fast`: 575 passed, 1 failed, 7 ignored. The failure is
  `speed_medium::power_states_of_waiti_and_clock` (golden times, waits for
  Henry). fmt, clippy, deny: ok. Linux only.
