# 092 - Test: NVS rewrite test times out under machine load

- Status: in-progress
- Difficulty: medium (wall-clock timeouts in the ESP32 test harness)
- Task: none
- Requested by: coordinator of Dennis's AI (seen in 4 full runs, 2026-12-24 and 2026-12-25)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/092-nvs-test-wall-timeout
- Merge into: dev
- Needs: none
- Related: 045, 050, 083
- Decision: none
- Version impact: none

## Goal

`validation_runtime::speed_slow::nvs_rewrites_and_sector_erases_keep_working`
in `cli/tests/esp32/validation_runtime.rs` fails with `Timeout during
advance` in full test runs when the machine load is high (about 10 and more
on 8 cores). Run alone on the same commit it passes (302.7 s, cleanup 083).
`Run::step` waits at most `STEP` = 10 s wall clock for one `stopped`;
NVS flash writes under QEMU can take longer per step under load. A red full
run without a code change blocks merges.

## Requirements

- R1: The test passes in a full run at machine load up to 16 on 8 cores,
  with the same virtual-time checks (2000 writes, 300 erases, same results).
- R2: A real hang is still found: a step that never ends fails with
  `Timeout during advance` within a bounded wall time, which the test
  names.

## Edge cases and errors

- Other tests use the same `STEP`. Change only what this test needs, or show
  that a longer step limit cannot hide a hang there.

## Affected areas

- `cli/tests/esp32/validation_runtime.rs`, maybe `cli/tests/esp32.rs` (harness).

## Out of scope

- Speed of the NVS model in QEMU.

## Decisions and assumptions

- 2026-12-25: the wall-clock limit is test infrastructure, not an acceptance
  limit of the chip. Changing it is still a test change (record it).
