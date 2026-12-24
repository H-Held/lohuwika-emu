# 009 - Progress

Updated: 2026-12-19 15:10 UTC

## State

Code, tests, docs done. Merge waits for Henry's answer:
`decisions/open/2026-12-19-009-trace-hello-golden.md` on `dev`.

## Next step

1. Answer A: change line 2 of the four `cli/tests/traces/atmega328p_*.jsonl`
   (`"pwm"` after `"power"`, `bytes` 1010 to 1016), own commit with
   `Test-Change: TC-009-3`, five places.
2. Merge `dev`, full test run, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-19: own timer model in `simavr/bridge.c` from the registers, not
  simavr's edges. simavr 1.7 has no phase correct modes with fixed TOP and is
  wrong at OCR = TOP (ticket 070).
- 2026-12-19: bridge starts in edge mode; command `pwm` after the engine
  agreed. Edges without `pwm` stay as they were.
- 2026-12-19: notice code `EMU035`, because `EMU020` is taken (Renode).
- 2026-12-19: channel names `timer0_a` ..., as the example in DRAFT 9.6.
- 2026-12-19: a change in phase correct modes can need an `edge` before the new
  `pwm`: else the old waveform rises once more.
- (assumed) A new `ICR1` counts from the next BOTTOM; the chip takes it at once.

## Rejected approaches

- PWM from measured edges: needs periods to pass, wrong where simavr is wrong.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test avr --test cli` | 39 passed, 2 failed (golden traces); 12 passed |
| `cargo test --workspace --release --locked --no-fail-fast` (c2da81c) | 562 passed, 2 failed (golden traces, see State), 11 ignored |
| new tests with the old bridge program | 4 of 5 fail, as expected |
| `replay` of changed copies of the four traces | all `replay ok` |

## Test changes

- TC-009-1: hello of `atmega328p` offers `pwm` (R1).
- TC-009-2: help names `--pwm-notice-edges` (R4).
- TC-009-3: line 2 of the four golden AVR traces offers `pwm`, `bytes` 1016
  (Henry, 2026-12-21, decision A).

## Open problems

- While the CPU is awake, simavr's edges are up to 3 cycles late, the `pwm`
  times are not: R6 is exact to the ps only for a sleeping CPU.
