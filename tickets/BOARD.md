# Ticket board

Last updated: 2026-12-25. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 009 | AVR target: `pwm` message for timer PWM, notice for long edge-only runs | in-progress | hard | dennisclaude1 | dev | emu#005 (done) |
| 018 | Prebuilt emulator package for the installer | in-progress | hard | DennisPockrandt | dev | emu#006, emu#007, emu#008 (all done) |
| 019 | RTL on Windows without own build: evaluate two routes | ready | medium | none | dev | emu#008 (done) |
| 043 | [ESP32 (classic) in the prebuilt package: ROM lookup like ESP32-S3](043-esp32-rom-in-package/rd.md) | blocked | medium | none | dev | 018 (package on `dev`) |
| 056 | [Closer instruction timing than 4 ns per instruction](056-instruction-timing/rd.md) | ready | medium | none | dev | 053 (done) |
| 063 | [ESP32-S3: light sleep and deep sleep run and are reported as `power`](063-esp32s3-light-sleep/rd.md) | in-progress | expert | dennisclaude1 | dev | none |
| 068 | [fetch-verilator.sh: build fails with flex 2.7.20 (yyread defined twice)](068-verilator-flex-yyread/rd.md) | in-progress | easy | dennisclaude1 | dev | none |
| 070 | [AVR without `pwm`: wrong or missing PWM edges of simavr](070-avr-edge-mode-pwm-faults/rd.md) | blocked | medium | none | dev | 009 |
| 073 | [ESP32-S3: light and deep sleep do not turn the simulated Wi-Fi off](073-wifi-sleep/rd.md) | blocked | medium | none | dev | 063 |
| 074 | [ESP32, ESP32-S3: DAC outputs and touch pins](074-esp32-dac-touch/rd.md) | blocked | expert | none | dev | LoHuWiKa#243 |
| 079 | [Run every pin function of the matrix (esp32, esp32s3)](079-pin-function-matrix-run/rd.md) | in-progress | expert | dennisclaude1 | dev | 078 (done) |
| 080 | [Memory limits and NVS retention per matrix (esp32, esp32s3)](080-memory-nvs-matrix/rd.md) | in-progress | hard | dennisclaude1 | dev | 078 (done) |
| 084 | [Chip matrix loader: wrong checks for large numbers](084-matrix-number-checks/rd.md) | in-progress | easy | dennisclaude1 | dev | none |
| 085 | [`serve --module` offers pads that have no module pin](085-module-pads-without-pin/rd.md) | ready | medium | none | dev | none |
| 086 | [ESP32, ESP32-S3: internal pull-up of the pads](086-esp32-pad-pulls/rd.md) | blocked | hard | none | dev | 079 |
| 087 | [ESP32, ESP32-S3: an open-drain output high releases the line](087-open-drain-release/rd.md) | blocked | medium | none | dev | 079 |
| 088 | [ESP32, ESP32-S3: I2C master signals on the GPIO matrix pins](088-i2c-pins/rd.md) | blocked | expert | none | dev | 079 |
| 089 | [ESP32, ESP32-S3: SPI2 master transfers and signals on the pins](089-spi-master-pins/rd.md) | blocked | expert | none | dev | 079 |
| 090 | [ESP32: UART pins through the GPIO matrix](090-esp32-uart-matrix/rd.md) | blocked | hard | none | dev | 079 |
| 091 | [ESP32-S3: the first light sleep with timer wake-up is 1 % short](091-first-light-sleep-short/rd.md) | blocked | hard | none | dev | 063 |
| 092 | [Test: NVS rewrite test times out under machine load](092-nvs-test-wall-timeout/rd.md) | ready | medium | none | dev | none |

## Releases

Open release: **0.1.0** ([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.1.0.md)). Next: 0.2.0
([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.2.0.md)). Order: cleanup ticket, then open-release
"Must" tickets, then any `ready` ticket.

- 0.1.0 Must: 013, 014, 015, 016, 017, 018. Nice: 012.
- 0.2.0 Must: **020**, 010. Nice: 009, 019.

## Can start now

- 092: `nvs_rewrites_and_sector_erases_keep_working` times out in full runs under load, passes alone (2026-12-25).
- 084, 085: bugs found by cleanup 083 (2026-12-25). 085 changes `bridge/src/qemu.rs` (areas of 018, 063).
- 056: 053 merged 2026-12-25. R1 is documented error bounds only per
  [decision](../decisions/closed/2026-12-20-056-instruction-timing.md) (Henry, 2026-12-21, A).
- 018: package must also ship `renode/` next to the program (`package.ps1` and very likely `package.sh:96`); found by the Windows test of 018 (Henry's PC, 2026-12-21, `fd55c66`). The lookup is done (emu#081, 2026-12-24): env `LOHUWIKA_EMU_RENODE_SCRIPTS`, `renode/` next to the program, `renode/` in the working directory.
- **Priority (Henry, 2026-12-21): 078 first, then 079 and 080.** 078 merged 2026-12-25: 079 and 080 can start (matrix files and loader on `dev`, `docs/chip-matrix.md`). New chip supported only with green matrix.
- 018: also R3 of 062: ship `esp32s3-demo.bin` next to the ELF (2026-12-19).
- 068: found by cleanup 065 (2026-12-19).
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
- 018: prebuilt emulator package (006, 007, 008 merged 2026-12-09). The
  ESP32-S3 ROM is not shipped, it is downloaded at first start (R10, Henry
  2026-12-09).
- 019: RTL on Windows (008 merged 2026-12-09); needs a Windows machine
  (Dennis).
- 009: emu#005 (AVR target with simavr) on `dev` since 2026-12-08.
  plan: LoHuWiKa `docs/RELEASE_0.1.0.md`.

## Waiting (and why)

- 091: needs 063 (gap test on `dev`). Found by 063 at its merge (2026-12-25).
- 086 to 090: gaps found by the matrix run 079 (2026-12-25); they need the gap tests of 079 on `dev`.
- 009: merge free, golden traces per [decision](../decisions/closed/2026-12-19-009-trace-hello-golden.md)
  (Henry, 2026-12-21, A). 070: needs 009 (2026-12-19).
- 063: merge free, golden times per [decision](../decisions/closed/2026-12-19-063-power-trace-golden.md)
  (Henry, 2026-12-21, A). 053 and 052 merged 2026-12-25: measure the times again. 073: needs 063 (2026-12-19).
- 043: needs 018 (Dennis's AI, 2026-12-11).

## Stale locks

- 018: DennisPockrandt, last push 2026-12-13, expected duration 3d. Blocks 043.
- 063: dennisclaude1, last push 2026-12-19 19:46 UTC, no expected duration. Blocks 073.

## Open decisions

None.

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
  planned; wider `list-targets` columns.
- TC-007-2 (emu#007, archived): help names ELF for the STM32 targets.
- TC-008-1 (emu#008, archived): `StartOptions` literal gets `..default()`.
- TC-008-2 (emu#008, archived): rtl_verilator available except on Windows; `EMU002`
  checks Windows-only.
- TC-008-3 (emu#008, archived): help names the rtl_verilator options.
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
- TC-052-2 (emu#052): printf flood tests expect line-timed output.
- TC-052-3 (emu#052): ESP32 runs end 20 ms later (boot log at its line time).
- TC-052-4 (emu#052): golden ESP32-S3 power trace: five boot times, run end 65 ms.
- TC-052-5 (emu#052): ESP32-S3 ADC test reads only complete lines.
