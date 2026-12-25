# 090 - Progress

Updated: 2026-12-25 10:30 UTC

## State

- Patch `qemu/patches/0029-esp32-uart-matrix-routes.patch`: the ESP32 GPIO
  model gets `func_in_off` 0x130 and the UART0 to UART2 signals; the route
  code of 0008 does the rest.
- `bridge/src/qemu.rs`: `uart_routing: true` for the ESP32.
- `cli/tests/esp32/matrix.rs`: emu#090 cells moved from `gap()` to
  `fixed()`; `#[ignore]` of `esp32_gap_090` removed; new negative tests.
- New negative tests: `uart::esp32_uart_tx_leaves_the_io_mux_pin`,
  `uart::esp32_uart_rx_on_a_pad_without_route_is_dropped` (matrix.rs),
  `uart_input_on_en_is_p0010` (classic.rs).
- `esp32_uart_today` failed with patch 0029 (C3), then removed.
- dev with emu#088 (0027) merged at d25e6b9; QEMU rebuild running.

## Next step

Rerun matrix tests on QEMU 0001-0025 + 0027 + 0029, rerun the NVS test,
then the full run with hold.sh and the merge.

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
| `cargo test --release --locked -p lohuwika-emu --test esp32 esp32_uart_today` (QEMU with 0029) | FAILED as wanted: `left: ["GPIO4"]`, `right: ["GPIO10"]` |
| same, `-- esp32_gap_090 matrix::speed_medium::uart uart_input_on_en_is_p0010 the_pull_up the_open_drain every_cell_is_counted` | `ok. 7 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu-bridge --lib` | `ok. 140 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu --test esp32` (before merging 088, load 11) | `207 passed; 1 failed; 6 ignored`: `nvs_rewrites_and_sector_erases_keep_working` hit the 10 s wall limit (emu#092) |

## Test changes

- TC-090-1: `#[ignore]` of `esp32_gap_090` removed, body unchanged;
  `esp32_uart_today` removed (rd.md R3).
- TC-090-2: bookkeeping tests of 086, 087 and 088: GPIO1, GPIO3 now run.
- TC-090-3: ESP32 UART receivers on every GPIO, not EN (bridge unit tests).

## Open problems
