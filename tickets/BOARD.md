# Ticket board

Last updated: 2026-12-26. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 019 | RTL on Windows without own build: evaluate two routes | ready | medium | none | dev | emu#008 (done) |
| 105 | [Windows and macOS CI red: EMU028 names the wrong cache folder since 099](105-rom-cache-error-path-win-mac/rd.md) | in-progress | easy | dennisclaude1 | dev | none |
| 101 | [package.ps1: Python probe stops the script under Windows PowerShell 5.1](101-package-ps1-python-probe/rd.md) | ready | easy | none | dev | none |
| 102 | [package.ps1: x86_64 check also passes on Windows ARM64](102-package-ps1-x64-check/rd.md) | ready | easy | none | dev | none |
| 100 | [CI package jobs: ESP32 ROMs and examples for the esp32 package run](100-ci-esp32-package/rd.md) | blocked | easy | none | dev | decision [100](../decisions/open/2026-12-25-100-ci-esp32-package.md) |
| 074 | [ESP32, ESP32-S3: DAC outputs and touch pins](074-esp32-dac-touch/rd.md) | blocked | expert | none | dev | LoHuWiKa#243 |
| 094 | [ESP32-S3: after a light sleep the CPU runs at 80 MHz instead of its clock](094-esp32s3-clock-after-light-sleep/rd.md) | blocked | medium | none | dev | decision [094](../decisions/open/2026-12-25-094-boot-times-and-wifi-line-order.md) |
| 095 | [Endpoint reports a released open-drain pin as released](095-open-drain-released-level/rd.md) | blocked | medium | none | dev | protocol change in LoHuWiKa |

## Releases

Open release: **0.1.0** ([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.1.0.md)). Next: 0.2.0
([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.2.0.md)). Order: cleanup ticket, then open-release
"Must" tickets, then any `ready` ticket.

- 0.1.0 Must: 013, 014, 015, 016, 017, 018. Nice: 012.
- 0.2.0 Must: **020**, 010. Nice: 009, 019.

## Can start now

- 101, 102: bugs found by cleanup 099 in `scripts/package.ps1` (2026-12-26). 101 needs Windows PowerShell 5.1 to confirm.
- 097, 098: bugs found by cleanup 096 in the QEMU patches of 088 and 089 (2026-12-25; both done).
- 086 to 090: gaps found by the matrix run 079 (merged 2026-12-25; all done 2026-12-25); each removed the `#[ignore]` of its gap tests in `cli/tests/esp32/matrix.rs`.
- 084, 085: bugs found by cleanup 083 (2026-12-25). 085 changes `bridge/src/qemu.rs` (areas of 018, 063).
- **Priority (Henry, 2026-12-21): 078 first, then 079 and 080.** 078 merged 2026-12-25: 079 and 080 can start (matrix files and loader on `dev`, `docs/chip-matrix.md`). New chip supported only with green matrix.
- 047, 056: gaps found by the validation suite 045 (merged 2026-12-13); 050 done with 045.
- 044: found by 038 (2026-12-11). 041, 042: found by 030/031 (2026-12-11). 022: 021 merged 2026-12-11. 028: LoHuWiKa#097 merged 2026-12-11.
- 038 to 040: bugs found by the ultrasonic board co-simulation (Lucas, 2026-12-11). All `Needs: none`, can run in parallel; 038 and 040 share the QEMU GPIO patch (merge early).
- 030 to 036: bugs found by cleanup 029 (2026-12-11); 032 to 036 radio
  (before 025, 027 build on it).
- 021, 023: Henry's request of 2026-12-11 (ESP32 target, upload).
- 012: protocol trace (Henry, 2026-12-08: early). Cleanup 011 merged
  2026-12-08.
- 013 to 017: bugs found by cleanup 011 (fetch destination, ELF device name,
  sample after event, checkpoint capability, reply timeout).
- 019: RTL on Windows (008 merged 2026-12-09); needs a Windows machine
  (Dennis).
- 009: emu#005 (AVR target with simavr) on `dev` since 2026-12-08.
  plan: LoHuWiKa `docs/RELEASE_0.1.0.md`.

## Waiting (and why)

- 100: changes `.github/workflows/rust.yml` (protected); waits for decision 100. Until then the CI job `package` fails in `package_runs_esp32_blink_offline` (emu#043).

## Stale locks

None.

## Open decisions

- [100](../decisions/open/2026-12-25-100-ci-esp32-package.md): CI package jobs
  pass the ESP32 ROMs and examples (2026-12-25).
- [094](../decisions/open/2026-12-25-094-boot-times-and-wifi-line-order.md): golden boot
  times and the Wi-Fi line order with the ESP32-S3 clock fix (2026-12-25).

Closed on 2026-12-21:
[009](../decisions/closed/2026-12-19-009-trace-hello-golden.md),
[053](../decisions/closed/2026-12-19-053-power-trace-golden.md),
[063](../decisions/closed/2026-12-19-063-power-trace-golden.md),
[056](../decisions/closed/2026-12-20-056-instruction-timing.md).

Closed on 2026-12-09:
[006](../decisions/closed/2026-12-09-006-esp32-codes-boot-ci.md),
[007](../decisions/closed/2026-12-09-007-stm32-ci-codes.md),
[008](../decisions/closed/2026-12-09-008-rtl-licence-ci-finish.md).

## Test changes

- TC-005-1 (emu#005, archived): atmega328p no longer `planned`.
- TC-005-2 (emu#005, archived): simavr tests compile only on Linux.
- TC-006-1 (emu#006, archived): esp32s3 no longer `planned`.
- TC-006-2 (emu#006, archived): help names the esp32s3 flash image.
- TC-007-1 (emu#007, archived): STM32 targets no longer `planned`; rtl_verilator
- TC-090-1 (emu#090): `esp32_gap_090` runs, `esp32_uart_today` removed.
- TC-090-2 (emu#090): 086 to 089 bookkeeping tests: ESP32 GPIO1, GPIO3 run.
- TC-090-3 (emu#090): ESP32 UART receivers on every GPIO, not EN.
- TC-092-1 (emu#092): NVS rewrite test waits 60 s wall clock per step instead of 10 s.
- TC-091-1 (emu#091): GPIO wake-up of a light sleep expected 433 to 453 us after the edge.
  planned; wider `list-targets` columns.
- TC-007-2 (emu#007, archived): help names ELF for the STM32 targets.
- TC-008-1 (emu#008, archived): `StartOptions` literal gets `..default()`.
- TC-008-2 (emu#008, archived): rtl_verilator available except on Windows; `EMU002`
  checks Windows-only.
- TC-008-3 (emu#008, archived): help names the rtl_verilator options.
- TC-018-1 (emu#018): esp32s3 `available` without ROM; missing ROM is `EMU028`.
- TC-018-2 (emu#018): esp32 tests expect `qemu-system-xtensa.exe` on Windows.
- TC-023-1 (emu#023, archived): help names `serve --serial` and `upload`.
- TC-033-1 (emu#033): radio docs sample trace advances `esp2` before
  `close`; same 3 lines expected.
- TC-035-1 (emu#035): 9 radio config value errors name their line.
  Entries stay after archiving.
- TC-037-1 (emu#037): `T_REPLY` 800 ms in the positive split-frame test.
- TC-022-1 (emu#022): help names `serve --module`, `--mem-report`, `modules`, `mem`.
- TC-028-1 (emu#028): message count 14, scripted target offers `power`.
- TC-028-2 (emu#028): simavr, Renode and QEMU endpoints offer `power`.
- TC-050-1 (emu#050): help names `serve --flash-endurance`, `--flash-endurance-action`.
- TC-046-1 (emu#046): every GPIO is an input; `every_gpio_is_an_input` no longer ignored, gap tests of 046 removed.
- TC-020-1 (emu#020): demo `btn` tests run, gap test of 046 removed.
- TC-062-1 (emu#062): missing ESP32 firmware file: `EMU018` text with the system error.
- TC-012-1 (emu#012): help names `serve --trace`, `replay`, `trace stats`.
- TC-010-1 (emu#010): emulator errors end with `bye` `P0014` in 9 tests.
- TC-010-2 (emu#010): `bye` codes go to `P0014`.
- TC-049-1 (emu#049): module pin test no longer ignored.
- TC-049-2 (emu#049): pins taken by the module offer no mode.
- TC-048-1 (emu#048): ESP32 `EN` and strapping test no longer ignored, gap test removed.
- TC-048-2 (emu#048): 36 ESP32 pins, `EN` is an input.
- TC-048-3 (emu#048): esp32 `hello` offers `EN`.
- TC-051-1 (emu#051): erase time test no longer ignored, upper bound added.
- TC-051-2 (emu#051): upload cut later with a smaller image, same text expected.
- TC-051-3 (emu#051): three complete upload tests are class slow.
- TC-047-1 (emu#047): ADC pin test no longer ignored, gap test removed.
- TC-047-2 (emu#047): QEMU endpoints offer `sample`.
- TC-047-3 (emu#047): `hello` offers `adc` on the ADC channels.
- TC-075-1 (emu#075): ESP32-S3 ADC test expects calibrated readings.
- TC-053-1 (emu#053): ESP32-S3 cycle counter expected at 240 MHz.
- TC-053-2 (emu#053): demo `BOOT` ends at 25 ms.
- TC-053-3 (emu#053): golden ESP32-S3 power trace: five boot times, run end 45 ms.
- TC-078-1 (emu#078): ESP32 has 34 GPIOs, GPIO20 refused with `P0002`.
- TC-078-2 (emu#078): module pins per module datasheet (WROOM-32E `r2` GPIO17 and S3 GPIO26 without PSRAM free).
- TC-052-1 (emu#052): UART gap tests of 045 no longer ignored.
- TC-086-1 (emu#086): matrix `pull-up` gap tests no longer ignored, `pull_up_today` removed.
- TC-086-2 (emu#086): ESP32-S3 bank 1 test expects GPIO32, GPIO43, GPIO44 high in `GPIO_IN1` (pull-ups).
- TC-088-1 (emu#088): matrix `i2c` gap tests no longer ignored, `i2c_today` removed.
- TC-089-1 (emu#089): matrix SPI gap tests no longer ignored, `spi_today` removed.
- TC-089-2 (emu#089): negative cell of `the_i2c_cells_of_088_run` is `uart-tx`, not `spi-out`.
- TC-052-2 (emu#052): printf flood tests expect line-timed output.
- TC-052-3 (emu#052): ESP32 runs end 20 ms later (boot log at its line time).
- TC-052-4 (emu#052): golden ESP32-S3 power trace: five boot times, run end 65 ms.
- TC-052-5 (emu#052): ESP32-S3 ADC test reads only complete lines.
- TC-009-1 (emu#009): `atmega328p` hello offers `pwm`.
- TC-009-2 (emu#009): help names `serve --pwm-notice-edges`.
- TC-009-3 (emu#009): golden AVR traces: hello line offers `pwm`.
- TC-063-1 (emu#063): golden ESP32-S3 power trace: boot wait 10 ms, messages 4 and 5.
- TC-063-2 (emu#063): first light sleep check moved to a gap test (emu#091, skip removed 2026-12-25).
- TC-085-1 (emu#085): module pin lists also leave out the `not_led_out` pads of the chip matrix.
- TC-087-1 (emu#087): open-drain gap tests run without `#[ignore]`; `open_drain_today` removed.
- TC-043-1 (emu#043): ESP32 ROMs no longer build files; missing ROM is `EMU028`.
- TC-043-2 (emu#043): package tests list `examples/esp32/blink.bin` and `esp32 available`.
- TC-105-1 (emu#105): ESP32 ROM test sets the cache variable of each system (macOS, Windows).
- TC-105-2 (emu#105): ROM lookup test joins the cache folder per part (Windows).
