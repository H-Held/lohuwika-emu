# 070 - AVR without `pwm`: wrong or missing PWM edges of simavr

- Status: in-progress
- Difficulty: medium (edges from the timer model of emu#009 instead of simavr)
- Task: none
- Requested by: dennisclaude1 (found by emu#009)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/070-avr-edge-mode-pwm-faults
- Merge into: dev
- Needs: emu#009 merged (timer model in `simavr/bridge.c`)
- Related: emu#005, emu#009
- Decision: none
- Version impact: Z

## Goal

An engine that does not agree `pwm` sees the waveform the chip gives. Today it
gets simavr 1.7's edges, which are wrong in some modes. Messages `pwm`
(emu#009) are not affected.

## Requirements

- R1: `OCRnx` = TOP, non-inverting: pin constantly high. Today: the pin goes
  low and stays low (seen: fast PWM, `OCR0A` 0 then 255, 2026-12-19).
- R2: Phase correct PWM with fixed TOP (Timer1 modes 1 to 3; Timer0 and
  Timer2 mode 1): edges as the datasheet. Today: no edges (seen: Timer1 mode
  1, `OCR1B`).
- R3: Phase correct, and phase and frequency correct modes with TOP in `ICR1`
  or `OCRnA`: period `2 * TOP` ticks. Today simavr counts `TOP + 1` (read in
  `avr_timer.c`, not measured).
- R4: A write of `PORTx` does not change a pin that the timer drives. Today:
  simavr puts the PORT bit on the pin (seen: `PB1`, Timer1 stopped while high,
  then a write of `PORTB`).
- R5: Edges built from the `pwm` messages of emu#009 equal the edges without
  `pwm` in every PWM mode, exact to the ps when the CPU sleeps.

## Edge cases and errors

- CTC toggling: edges as today.

## Affected areas

- `simavr/bridge.c`, `cli/tests/avr/pwm.rs`, `cli/README.md`, `CHANGELOG.md`.

## Out of scope

- simavr itself (fetched source, not patched).

## Decisions and assumptions

- 2026-12-19: own ticket. 009 R4 asks for edges as in emu#005.
- (assumed) The endpoint can already send a `pwm` event as edges (emu#006);
  the bridge could then always report `pwm`.
