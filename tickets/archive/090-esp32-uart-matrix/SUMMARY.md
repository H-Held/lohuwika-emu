# 090 - Summary

- Result: done. ESP32 UART0, UART1 and UART2 pins follow the GPIO matrix
  (as emu#040 for the ESP32-S3): `uart` outputs carry the routed TX pins
  (IO_MUX pin when not routed), `uart` input on any GPIO reaches the UART
  whose RX takes from it, UART0 moves off GPIO1 and GPIO3. QEMU patch
  `qemu/patches/0029-esp32-uart-matrix-routes.patch`; bridge
  `uart_routing: true` for the ESP32. `esp32_gap_090` runs without
  `#[ignore]`. `matrix: esp32: 375 cells, 350 pass, 0 ignored, 25 not run`;
  `matrix: esp32s3: 545 cells, 515 pass, 0 ignored, 30 not run`.
- Merged into: dev
- Version impact: Z (bug fix)
- Last complete progress: commit `c9296e9`, `tickets/090-esp32-uart-matrix/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | No split: one patch, one bridge flag | The route code of 0008 is generic; the ESP32 needed only its UART signal table (14, 17, 198) and IO_MUX pins |
| 2026-12-25 | Patch number 0029 | 0026 emu#094, 0027 emu#088, 0028 emu#089 (branches, then dev) |
| 2026-12-25 | 0029 sets no `func_in_off` | 0028 of emu#089 already keeps `GPIO_FUNCn_IN_SEL_CFG` at 0x130 |
| 2026-12-25 | `uart` input accepted on every ESP32 GPIO; a byte on a pad no UART listens on: `EMU013` once per pin; `P0010` only for `EN` (small deviation: rd.md said `P0010` as now) | The route is known only at run time; same rule as emu#040 for the ESP32-S3. No protocol change |
| 2026-12-25 | ESP32 cells of GPIO1 and GPIO3 belong to emu#090 in `fixed()` first, so `esp32_gap_090` runs them all | Same cell set as the old gap; 088 and 089 are done, so `gap()` is empty now |
| 2026-12-25 | TX on two pads not tested on the ESP32 | ESP-IDF v6.1.1 `uart_set_pin` releases the old pin, so the matrix firmware cannot route two pads; shared code, tested for the ESP32-S3 in `cli/tests/esp32/route.rs` |

## Rejected approaches

- `func_in_off` next to `func_out_off` in `esp32.c`: the same lines as 0028.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `86aedaa`: `dev` 88ac611 with 088, 089, 096 merged; QEMU 0001 to 0025, 0027 to 0029) | exit 0; summed 763 passed, 0 failed, 2 ignored (`esp32`: `ok. 218 passed; 0 failed; 2 ignored`; ignored: gaps emu#056, emu#025) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix:: -- --include-ignored --nocapture` (QEMU 0001-0025, 0027 to 0029, commit `b89a357`) | `38 passed; 1 failed` (`the_spi_cells_of_089_run`, fixed in `690c61b` by TC-090-2); count lines above |
| `... esp32_uart_today` with patch 0029 | FAILED as wanted (C3): `left: ["GPIO4"]`, `right: ["GPIO10"]`; then removed |
| `uart::esp32_uart_tx_leaves_the_io_mux_pin`, `uart::esp32_uart_rx_on_a_pad_without_route_is_dropped`, `classic::...::uart_input_on_en_is_p0010` | ok (C2: EMU013 once for GPIO5; `P0010 ... pin 'EN' has no UART receiver`) |
| Required `matrix -- --include-ignored` | no matrix test is ignored any more; all ran in the full run above |
| `cargo test --release --locked -p lohuwika-emu-bridge --lib` | `ok. 140 passed; 0 failed` |
| `cargo fmt --check`, clippy `-D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok`; hygiene 24 passed |

## Test changes

- TC-090-1: `esp32_gap_090` without `#[ignore]` (body unchanged),
  `esp32_uart_today` removed, emu#090 cells from `gap()` to `fixed()`.
- TC-090-2: bookkeeping tests of 086 to 089 count ESP32 GPIO1, GPIO3 as run
  and their cells by ticket prefix.
- TC-090-3: bridge unit tests: ESP32 UART receivers on every GPIO, not EN.

## Open points

- No matrix gap is open; `gap()` returns none and the `today` module only
  keeps the removal notes.
- `nvs_rewrites_and_sector_erases_keep_working` hit its 10 s wall limit
  once at load 11 (emu#092); passed alone in 426 s.
- The console of a moved UART0 is no longer in the `serve` log or the
  `lohuwika_mem` watch (both follow GPIO1), as on the ESP32-S3.
- The shared QEMU must be rebuilt with patch 0029 (coordinator).
