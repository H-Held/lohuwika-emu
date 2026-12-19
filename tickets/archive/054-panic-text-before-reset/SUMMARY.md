# 054 - Summary

## Result

When the firmware resets the chip (panic with reboot, `esp_restart`,
watchdog), the UART text that still waits for the line goes out at its line
time. Then QEMU ends as before (`EMU010`).

`qemu/hooks/lohuwika_emu_core.c` (`lohuwika_emu_core_reset`), called by patch
`qemu/patches/0017-panic-text-before-reset.patch`. QEMU must be built again
(`sh scripts/build-qemu.sh`).

## Decisions

2026-12-19:

- The core sends the bytes itself while the CPU thread waits in the reset
  request: no guest instruction runs, no extra QEMU timer, testable without
  QEMU.
- Inputs during that time are dropped: the chip is in reset.
- `EMU010` stays: a reboot inside the session is not part of this ticket.

## Rejected approaches

- Stop the cores and let QEMU's clock run until the queue is empty: needs
  code in both machine models.

## Tests

- `panic_text_arrives_before_the_reboot_ends_the_session` (ESP32-S3, image
  `panic`): fails without patch `0017` (no panic text at all).
- `bridge/tests/abi.rs`, without QEMU:
  `bytes_that_wait_at_a_reset_still_go_out`; negative:
  `reset_without_waiting_bytes_ends_at_once`,
  `quit_while_bytes_wait_at_a_reset_ends_the_emulator`.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D
  warnings`, `cargo deny check`: ok.
- `cargo test --workspace --release --locked --no-fail-fast`: 574 passed, 0 failed, 8
  ignored (on 200bcda).
- Not run here: Windows, macOS.

## Test changes

None.

## Open points

- Not tested with ESP32 firmware: no `panic` image for that chip, the build
  script is in the area of 018 (locked). Same code for both chips.
- More than 1024 waiting bytes still end the session with `EMU015` (052).

## Version impact

Y. Last complete `PROGRESS.md`: 200bcda.
