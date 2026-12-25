# 009 - Summary

Merged: 2026-12-25 into `dev`. Version impact: Y.

## Result

The `atmega328p` target offers capability `pwm`. With `pwm` agreed, the bridge
sends one `pwm` message per change of a timer PWM (period, duty, polarity),
instead of every edge. Timer stop or a port pin gives an `edge` with the final
level. Without `pwm`, edges stay as in emu#005. A notice `EMU035` is printed
when one horizon would give more than `--pwm-notice-edges` edges on one pin
(default 100000, 0 = off). Users must run `sh scripts/fetch-avr.sh` again,
because the new version needs the new bridge program.

## Decisions

- 2026-12-19: The timer model in `simavr/bridge.c` works from the registers,
  not from simavr's edges. simavr 1.7 has no phase correct modes with fixed
  TOP and is wrong at OCR = TOP (ticket 070).
- 2026-12-19: The bridge starts in edge mode. It switches with command `pwm`
  after the engine agreed.
- 2026-12-19: The notice code is `EMU035`, not `EMU020` as in R4, because
  `EMU020` is taken (Renode).
- 2026-12-19: Channel names are `timer0_a` and so on, as the example in DRAFT 9.6.
- 2026-12-19: A change in phase correct modes can need an `edge` before the
  new `pwm`. Otherwise the old waveform rises once more.
- 2026-12-19 (assumed): A new `ICR1` counts from the next BOTTOM. The chip
  takes it at once.
- 2026-12-21: Henry answered A for the golden traces
  (`decisions/closed/2026-12-19-009-trace-hello-golden.md`).

## Rejected

- PWM from measured edges: periods must pass first, and it is wrong where
  simavr is wrong.

## Tests

| Command | Result |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test avr` (2026-12-24) | 41 passed, 0 failed |
| new tests with the old bridge program (2026-12-19) | 4 of 5 fail, as expected |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on a8189c4 | 689 passed, 1 failed, 2 ignored |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |

The one failure was `validation_runtime::speed_slow::nvs_rewrites_and_sector_erases_keep_working`
(`Timeout during advance`, load about 7). Alone on a8189c4 it gave `ok. 1 passed`
in 292.35 s. It is an ESP32 test that this ticket does not touch. It failed the
same way in other full runs under load (ticket 092). The run used the merged
working tree; the merge conflicts were only in three Markdown files.

After a8189c4 only `tickets/` changed. Not run here: Windows, macOS.

## Test changes

- TC-009-1: the `atmega328p` hello offers `pwm`.
- TC-009-2: the help names `serve --pwm-notice-edges`.
- TC-009-3: line 2 of the four golden AVR traces offers `pwm`, and `bytes` is
  1016 (Henry's decision A).
- Details: `docs/TEST_CHANGES.md`.

## Open points

- While the CPU is awake, simavr's edges are up to 3 cycles late, but the `pwm`
  times are not. R6 is exact to the ps only for a sleeping CPU.
- 070 can start now.

## Last complete PROGRESS.md

Commit 753f70d.
