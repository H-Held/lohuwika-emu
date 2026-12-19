# 054 - Panic with reboot: keep the panic text before QEMU ends

- Status: in-progress
- Difficulty: medium (flush UART queue at reset)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/054-panic-text-before-reset
- Merge into: dev
- Needs: none
- Related: 045
- Decision: none
- Version impact: Y

## Goal

With ESP-IDF's default panic handler (print, reboot) the session ends at the reset and the panic text still waiting for the line is lost (EMU010).

## Requirements

- R1: The ignored test(s) none yet: add one with a reboot firmware in `cli/tests/esp32/validation_runtime.rs` pass without `#[ignore]` (details: `docs/esp32-validation-runtime.md`).

## Out of scope

- Other gaps of 045.
