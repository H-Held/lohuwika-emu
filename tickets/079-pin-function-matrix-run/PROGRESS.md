# 079 - Progress

Updated: 2026-12-25 02:00 UTC

## State

Started. Branch `ticket/079-pin-function-matrix-run` (the lock names it;
`rd.md` says `ticket/079-pin-function-run`).

## Next step

Firmware `examples/components/lohuwika_matrix` with `examples/<chip>/matrix`,
then the host test `cli/tests/esp32/matrix.rs`; exploration run over all
cells, then gap tickets.

## Decisions and assumptions

- 2026-12-25: sessions per chip by pin mode (`out`, `in`, `adc`), because a
  pin has one mode per session. The console pins (UART0) run in own
  sessions with UART0 moved through the GPIO matrix, selected by a pin the
  host drives high before the boot.

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
