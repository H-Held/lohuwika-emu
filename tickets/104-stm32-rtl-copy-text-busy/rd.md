# 104 - STM32 and RTL tests: same ETXTBSY race as 103 when they start a copied program

- Status: in-progress
- Difficulty: easy (test helper; reuse the approach of 103)
- Task: none
- Requested by: Dennis's AI (found by ticket 103, 2026-12-26)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/104-stm32-rtl-copy-text-busy
- Merge into: dev
- Needs: none
- Related: 103
- Decision: none
- Version impact: none

## Goal

Ticket 103 proved that a test which writes a program with `std::fs::copy`
and then starts it can fail with ETXTBSY ("Text file busy"): another test
thread forks a child that inherits the write fd until its `exec`.
`cli/tests/stm32.rs` (copy of the `lohuwika-emu` binary, about line 680) and
`cli/tests/rtl.rs` (about line 364) do the same. They have not failed yet.

## Requirements

- R1: Both tests write the program they start in a way that never leaves a
  write fd in the test process (as `copy_program` of 103 does), shared with
  103's helper where possible.
- R2: A stress reproduction like 103's shows the race before the fix (or, if
  it cannot be reproduced, the reason is recorded) and passes after.

## Edge cases and errors

- Non-Linux systems keep their current copy.

## Affected areas

- `cli/tests/stm32.rs`, `cli/tests/rtl.rs`, `cli/tests/avr.rs` or a shared
  helper in `cli/tests/common/`.

## Out of scope

- Product code (103 found no product path with this race).

## Decisions and assumptions

- 2026-12-26: not a test change under `docs/TEST_CHANGES.md` if only the
  setup changes (same reasoning as 103).
