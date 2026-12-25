# 090 - Progress

Updated: 2026-12-25 09:55 UTC

## State

- Patch `qemu/patches/0029-esp32-uart-matrix-routes.patch`: the ESP32 GPIO
  model gets `func_in_off` 0x130 and the UART0 to UART2 signals; the route
  code of 0008 does the rest.
- `bridge/src/qemu.rs`: `uart_routing: true` for the ESP32.
- `cli/tests/esp32/matrix.rs`: emu#090 cells moved from `gap()` to
  `fixed()`; `#[ignore]` of `esp32_gap_090` removed; new negative tests.
- QEMU build of this worktree running.

## Next step

Build QEMU, run `esp32_uart_today` (must fail), then `matrix` tests.

## Decisions and assumptions

- 2026-12-25: patch number 0029. 0026 is emu#094, 0027 emu#088, 0028
  emu#089 (their branches).
- 2026-12-25: the hunk sits after the RTC pulls of 0024, not next to
  `func_out_off`, because 0028 (emu#089) also sets `func_in_off` there.
- 2026-12-25: `uart` input is accepted on every ESP32 GPIO (as emu#040);
  a byte on a pad no UART listens on gives `EMU013` once per pin. P0010
  stays for EN. Reason: the route is known only at run time.

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

- TC-090-1: `#[ignore]` of `esp32_gap_090` removed, body unchanged;
  `esp32_uart_today` removed (rd.md R3).
- TC-090-2: bookkeeping tests of 086 and 087: GPIO1, GPIO3 now run.

## Open problems
