# 052 - UART TX FIFO with back-pressure: printf blocks, no EMU015 at 1024 bytes

- Status: in-progress
- Difficulty: hard (FIFO fill level from the line rate; qemu/hooks TX_QUEUE)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/052-uart-tx-backpressure
- Merge into: dev
- Needs: none
- Related: 045
- Decision: none
- Version impact: Y

## Goal

The TX FIFO empties at once: printf never blocks, ISR output never interleaves, more than 1024 waiting bytes end the session with EMU015 (also the ESP-IDF INFO boot log).

## Requirements

- R1: The ignored test(s) `gap_printf_flood_blocks_like_a_real_uart`, `gap_isr_output_interleaves_with_a_blocked_printf`, `gap_printf_flood_of_3000_bytes_arrives`, `gap_boot_log_at_info_arrives_and_delays_app_main` in `cli/tests/esp32/validation_runtime.rs` pass without `#[ignore]` (details: `docs/esp32-validation-runtime.md`).

## Out of scope

- Other gaps of 045.
