# 079 - Run every pin function of the matrix (esp32, esp32s3)

- Status: in-progress
- Difficulty: expert (firmware + host side, GPIO matrix routing, timing, many cases)
- Task: none
- Requested by: Henry
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/079-pin-function-run
- Merge into: dev
- Needs: 078 (matrix files and loader on dev)
- Related: 045, 080, 074 (DAC, touch)
- Decision: none
- Version impact: none

## Goal

Not only list pins, but use each function on each pin in the emulator and
measure the result from outside. One command firmware per chip family is
flashed once (virtual); the host test drives it through all matrix cells and
checks what arrives at the pins. Green means: every listed function works on
every listed pin in the emulator.

## Requirements

- R1: Firmware `examples/<chip>/matrix` (esp32, esp32s3): reads commands on
  UART0 (`<pin> <function> <args>`), configures, answers `ok` or
  `err <reason>`. No result values from firmware are used as pass criterion.
- R2: Host test `cli/tests/esp32/matrix.rs` (module `speed_medium` or
  `speed_slow` after measuring) acts as counterpart over the endpoint protocol:
  - output high/low: host sees level and edge time
  - input + pull: host drives or leaves open, firmware reports read value back
    over UART, host compares to what it drove
  - PWM: host measures frequency and duty (±1 % or the documented LEDC
    resolution)
  - ADC: host sets voltage with `adc`, firmware sends raw code, host compares
    with matrix attenuation and range rule
  - UART via GPIO matrix: host loops bytes on the routed pins
  - I2C, SPI: routing only, level and edge on the routed pins
  - open-drain: with pull-up, firmware writes 0 and 1, host sees the levels
    (assumed; release against push-pull: verify that the protocol shows it,
    else gap per R5)
  - input-only: output is refused with `err not-allowed`
- R3: All cells of the matrix: each function on each pin it lists. DAC and
  touch cells are not run (`not-run: emu#074`), strapping cells are attributes
  (`not-run: strapping, emu#048`). Run + ignored (R5) + not-run = matrix cells,
  printed `matrix: <chip>: <n> cells, <m> pass, <i> ignored, <k> not run`.
- R4: Plus random sequence (function changes across pins) with seed;
  default seed fixed in test, `LOHUWIKA_EMU_MATRIX_SEED` overrides; seed
  printed.
- R5: Function the emulator cannot do yet: `#[ignore = "gap emu#NNN: ..."]`
  test per cell group, bug ticket, test of today's behaviour (rule of 045 R5).
  No cell left out silently.
- R6: CI job `emulators` runs it (existing `speed_medium`/`speed_slow` filter).

## Edge cases and errors

- Function on pin not in matrix: firmware answers `err not-allowed`, host
  checks that pin did not change level.
- Command for missing pin: `err no-pin`.
- Firmware hangs: test time limit per cell 2 s, failure names chip, pin,
  function.

## Affected areas

- `examples/esp32/matrix/`, `examples/esp32s3/matrix/`, `examples/components/` (shared code)
- `cli/tests/esp32/matrix.rs`, `cli/tests/esp32.rs` (module), `scripts/` build of the firmware
- `docs/esp32-validation.md`

## Out of scope

- I2C, SPI device traffic (need device models; later ticket). Only routing via GPIO matrix is checked with level/edge.
- DAC and touch (emu#074).
- Real board.

## Team

- firmware: owns `examples/*/matrix/`, hard
- host: owns `cli/tests/esp32/matrix.rs`, expert
- Shared contract: `tickets/079-pin-function-matrix-run/contract.md` (command and answer format)

## Decisions and assumptions

- 2026-12-21: host test as counterpart over endpoint protocol, not firmware self report (Henry: other side measures).
- 2026-12-21: I2C/SPI traffic left out (assumed, needs device models).
- 2026-12-21: DAC, touch, strapping cells counted as not run, never dropped:
  n = m + ignored + k when all run cells pass (assumed).
