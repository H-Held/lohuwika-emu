# 090 - ESP32: UART pins through the GPIO matrix

- Status: blocked
- Difficulty: hard (QEMU patch as emu#040 for the ESP32 machine)
- Task: none
- Requested by: matrix run emu#079 (gap, rule of emu#045 R5)
- Locked by: none
- Base: dev
- Branch: ticket/090-esp32-uart-matrix
- Merge into: dev
- Needs: 079 (gap tests on `dev`)
- Related: 045, 079
- Decision: none
- Version impact: Z

## Goal

On the ESP32 a UART can use any pad through the GPIO matrix. The emulator
keeps UART TX on the IO_MUX pin (UART1 bytes arrive on GPIO10 when the
firmware routes TX to GPIO4), refuses `uart` input on other pins
(`P0010 invalid value for 'pin' in 'uart': pin 'GPIO0' has no UART
receiver`, session ends), and UART0 cannot move off GPIO1/GPIO3. emu#040
did this for the ESP32-S3. Found by the matrix run emu#079 (`uart-tx`,
`uart-rx` cells; all cells of GPIO1 and GPIO3, which need UART0 moved).

## Requirements

- R1: UART0, UART1 and UART2 TX through `GPIO_FUNCn_OUT_SEL_CFG` appear as
  `uart` messages on the routed pad; RX through `GPIO_FUNCn_IN_SEL_CFG`
  takes `uart` input on the routed pad.
- R2: the IO_MUX default pins work as before (`uart_echo`, emu#021).
- R3: the cells of emu#079 pass: the ignored test `esp32_gap_090` loses its
  `#[ignore]`, and `esp32_uart_today` is removed.

## Edge cases and errors

- Input on a pad no UART RX is routed to: `P0010` as now.
- TX routed to two pads: bytes on both (as emu#040).

## Affected areas

- `qemu/patches/`: ESP32 GPIO matrix UART routes (see 0008 for ESP32-S3).
- `cli/tests/esp32/matrix.rs`.

## Out of scope

- Other functions of the matrix run.

## Decisions and assumptions

- 2026-12-25: found by emu#079; the gap tests and the test of today's
  behaviour are in `cli/tests/esp32/matrix.rs`.
