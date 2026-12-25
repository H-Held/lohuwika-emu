# 070 - Progress

Updated: 2026-12-25 03:00 UTC

## State

Started. Plan: in edge mode (`pwm` not agreed) the bridge builds the edges of
a timer PWM from the timer model of emu#009 and drops simavr's edges of that pin.

## Next step

Change `simavr/bridge.c`, add tests for C1 to C5.

## Decisions and assumptions

- 2026-12-25: The edges come from the bridge, not from the endpoint's
  `PwmEdges`. Reason: the bridge then still sees the engine horizon, so the
  notice EMU035 keeps working; the Rust side stays unchanged.

## Ideas

## Rejected approaches

- Bridge always sends `pwm`, endpoint expands it (rd.md assumption): the
  endpoint then runs the bridge only to the next synthetic edge, so EMU035
  would no longer see the horizon.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
