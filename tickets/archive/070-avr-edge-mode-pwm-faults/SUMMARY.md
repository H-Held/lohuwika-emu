# 070 - Summary

Merged: 2026-12-25 into `dev`. Version impact: Z.

## Result

Without agreed `pwm`, the `atmega328p` bridge sends the edges of a timer PWM
from the timer model of emu#009, at their exact cycle, also while the CPU is
awake. simavr's edges of that pin are dropped. Only edges that change the
level are sent. R1 to R5 hold: constant high at `OCRnx` = TOP, edges in phase
correct modes with fixed TOP, period `2 * TOP` with TOP in `ICR1` or `OCRnA`,
no `PORTx` write on a timer pin, the same waveform as the `pwm` messages.
CTC toggling and plain GPIO stay simavr's edges. Golden traces unchanged.
Run `sh scripts/fetch-avr.sh` again (new bridge program).

## Decisions

- 2026-12-25: The bridge builds the edges, not the endpoint's `PwmEdges`
  (rd.md assumption). Reason: the endpoint would run the bridge only to the
  next synthetic edge, so notice EMU035 would no longer see the horizon. The
  Rust code is unchanged.
- 2026-12-25: Edge mode drops edges that keep the level. Reason: the edges that
  end a `pwm` keep the level; as plain edges they carry nothing.
- 2026-12-25: C4 compares level changes, with the `pwm` messages rebuilt as
  DRAFT 9.6. C5 changes `high_ps` and `period_ps` by 1 cycle, not 1 tick
  (stricter).
- 2026-12-25: Also fixed: an extra simavr edge at the start of a phase
  correct PWM, also with `pwm` (Timer1 mode 8: `edge 39 PB1 1`).

## Rejected

- Bridge always sends `pwm` and the endpoint expands it: loses EMU035 (above).

## Tests

| Command | Result |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test avr` (before merge) | 45 passed, 0 failed |
| new tests with the old bridge program | 3 of 4 fail (C1, C2 with C4, C3); C5 checks the comparison itself |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on 5a303fb (merged with `dev`) | 735 passed, 0 failed, 12 ignored |

New tests in `cli/tests/avr/pwm.rs` (`speed_medium`): 20 modes of Timer0, 1
and 2 from `cli/tests/avr/pwm_mode.c` (C2, C4), `ocr_at_top_without_pwm_stays_high`
(C1), `port_write_does_not_reach_a_timer_pin` (C3, C4),
`a_wrong_waveform_is_found` (C5). Not run here: Windows, macOS.

## Test changes

None. `test_firmware` in `pwm.rs` now builds into one folder per call.

## Open points

- After a timer releases a pin, simavr's pin value can differ from the level
  sent; a `PORTx` write to that value then gives no edge. Not seen in tests.
- Enabling `COMnx` on a pin driven high by `PORTx`: the chip drives the
  compare register at once; the model keeps the level until the next match
  (emu#009 model).

## Last complete PROGRESS.md

Commit 6211bc1.
