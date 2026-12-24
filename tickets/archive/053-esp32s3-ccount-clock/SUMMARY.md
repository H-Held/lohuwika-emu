# 053 - Summary

Merged: 2026-12-25 into `dev`. Version impact: Y.

## Result

On `esp32s3`, CCOUNT and CCOMPARE now count at the CPU clock the firmware
selects (240 MHz), not at 40 MHz. The change is QEMU patch
`qemu/patches/0018-esp32s3-cpu-clock.patch`. Waits counted in cycles now have
their real length. The firmware starts after about 32 ms instead of 41 ms.
Users must run `sh scripts/build-qemu.sh` again.

## Decisions

- 2026-12-19: Both cores use one clock, as on the ESP32 machine. Source: the CPU
  clock that is kept for the power messages (emu#028).
- 2026-12-19: The clock is 40 MHz after a reset (crystal), although the power
  message at time 0 says 80 MHz. With 80 MHz the ROM needed 5 more SYNC attempts
  in download mode, and the upload took 416 ms longer. With 40 MHz the upload
  steps keep their times.
- 2026-12-19: The instruction timing stays at `-icount shift=2`. That is emu#056.
- 2026-12-21: Henry answered A for the golden times
  (`decisions/closed/2026-12-19-053-power-trace-golden.md`).
- 2026-12-24: The times were measured again after merging `dev` (patches 0021,
  0022). They are the same five times as on 2026-12-19.

## Tests

| Check | Result |
|---|---|
| C1 `gap_esp32s3_cycle_counter_runs_at_240_mhz` | passes, no longer ignored |
| C2 QEMU without `0018` | C1 fails at about 40 MHz (2026-12-19) |
| C3 `integer_wrap_float_double_and_instruction_time` | passes, the instruction time is unchanged |

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on eff4f06 | 655 passed, 0 failed, 6 ignored |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |

After eff4f06 only `tickets/` changed. Not run here: Windows, macOS.

## Test changes

- TC-053-1: the ESP32-S3 cycle counter is expected at 240 MHz, and the gap test
  is no longer ignored.
- TC-053-2: demo `BOOT` ends at 25 ms instead of 40 ms.
- TC-053-3: five boot times in `cli/tests/traces/esp32s3_power.power`, and the
  run end of `power_states_of_waiti_and_clock` is 45 ms instead of 55 ms. This
  follows Henry's decision A. Without `0018`, power message 1 is `12266520000`,
  so the test fails.
- Details: `docs/TEST_CHANGES.md`.

## Open points

- The power message at time 0 says 80 MHz (emu#028), but the chip starts at the
  crystal.
- Next: 052 and 063 change the same golden file. Measure their times again
  after this merge.

## Last complete PROGRESS.md

Commit 8cbf53f.
