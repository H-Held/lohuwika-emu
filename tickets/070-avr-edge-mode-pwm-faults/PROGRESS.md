# 070 - Progress

Updated: 2026-12-25 03:40 UTC

## State

Done in code: in edge mode the bridge sends the edges of the timer model
(`simavr/bridge.c`), tests C1 to C5 in `cli/tests/avr/pwm.rs` pass.

## Next step

Full run, then merge.

## Decisions and assumptions

- 2026-12-25: The edges come from the bridge, not from the endpoint's
  `PwmEdges`. Reason: the bridge then still sees the engine horizon, so the
  notice EMU035 keeps working; the Rust side stays unchanged.

- 2026-12-25: Edge mode sends only edges that change the level. Reason: the
  terminator edges of `pwm` mode keep the level; as plain edges they say nothing.
- 2026-12-25: C4 compares level changes (waveform), with the `pwm` messages
  rebuilt by DRAFT 9.6. C5 uses 1 cycle instead of 1 tick (stricter).
- 2026-12-25: Found and fixed: in phase correct modes simavr set the pin at the
  timer start before the model owned it (extra edge, also with `pwm`).

## Ideas

## Rejected approaches

- Bridge always sends `pwm`, endpoint expands it (rd.md assumption): the
  endpoint then runs the bridge only to the next synthetic edge, so EMU035
  would no longer see the horizon.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test avr` | 45 passed, 0 failed |
| new tests with the old bridge program | 3 of 4 fail (C1, C2/C4, C3); C5 is a check of the comparison |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | ok |

## Test changes

None.

## Open problems
