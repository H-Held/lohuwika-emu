# Ticket board

Last updated: 2026-12-19. Rules: [README.md](README.md). Only the state on `dev`
counts.

| # | Title | Status | Difficulty | Locked by | Target | Needs |
|---|---|---|---|---|---|---|
| 009 | AVR target: `pwm` message for timer PWM, notice for long edge-only runs | ready | hard | none | dev | emu#005 (done) |
| 010 | Emulator errors as `bye` with the new draft code | ready | medium | none | dev | LoHuWiKa#043 (done, code P0014), emu#007 (done), emu#008 (done) |
| 012 | Protocol trace: record every message, replay as test | ready | medium | none | dev | none |
| 018 | Prebuilt emulator package for the installer | in-progress | hard | DennisPockrandt | dev | emu#006, emu#007, emu#008 (all done) |
| 019 | RTL on Windows without own build: evaluate two routes | ready | medium | none | dev | emu#008 (done) |
| 026 | [ESP-NOW between simulated ESP32 nodes](026-esp32-espnow/rd.md) | blocked | hard | - | dev | 024 (done), 025 |
| 027 | [Bluetooth Low Energy on ESP32 and ESP32-S3: advertising, scan, GATT](027-esp32-ble/rd.md) | ready | expert | none | dev | 024 (done) |
| 043 | [ESP32 (classic) in the prebuilt package: ROM lookup like ESP32-S3](043-esp32-rom-in-package/rd.md) | blocked | medium | none | dev | 018 (package on `dev`) |
| 047 | [ADC, DAC and touch pins on ESP32 and ESP32-S3](047-esp32-analog-pins/rd.md) | ready | expert | none | dev | none |
| 048 | [ESP32 target: `EN` input and strapping pins 0, 2, 5, 12, 15](048-esp32-en-strapping/rd.md) | ready | medium | none | dev | none |
| 049 | [`serve --module`: refuse the pins the module uses for flash and PSRAM](049-module-reserved-pins/rd.md) | ready | medium | none | dev | none |
| 051 | [Flash sector erase takes real time](051-flash-erase-time/rd.md) | ready | medium | none | dev | none |
| 052 | [UART TX FIFO with back-pressure: printf blocks, no EMU015 at 1024 bytes](052-uart-tx-backpressure/rd.md) | ready | hard | none | dev | none |
| 053 | [ESP32-S3 CCOUNT at the CPU clock (240 MHz)](053-esp32s3-ccount-clock/rd.md) | ready | medium | none | dev | none |
| 054 | [Panic with reboot: keep the panic text before QEMU ends](054-panic-text-before-reset/rd.md) | ready | medium | none | dev | none |
| 056 | [Closer instruction timing than 4 ns per instruction](056-instruction-timing/rd.md) | ready | expert | none | dev | none |
| 062 | [ESP32-S3 demo firmware: delivered ELF cannot be started](062-esp32s3-elf-firmware/rd.md) | ready | easy | - | dev | none |
| 063 | [ESP32-S3: light sleep and deep sleep run and are reported as `power`](063-esp32s3-light-sleep/rd.md) | ready | expert | - | dev | none |
| 064 | [ESP32 and ESP32-S3: radio states as `power` messages](064-esp32-radio-power-states/rd.md) | ready | hard | - | dev | none |
| 065 | [Cleanup after 020 to 061 (7 tickets since 057)](065-cleanup/rd.md) | in-progress | medium | dennisclaude1 | dev | none |
| 066 | [Wi-Fi: station cannot join when the own access point uses another channel](066-wifi-apsta-other-channel/rd.md) | ready | medium | - | dev | none |
| 067 | [Wi-Fi NAT: TCP flow to a silent firmware never ends](067-nat-silent-firmware/rd.md) | ready | easy | - | dev | none |
| 068 | [fetch-verilator.sh: build fails with flex 2.7.20 (yyread defined twice)](068-verilator-flex-yyread/rd.md) | blocked | easy | - | dev | 018 |

## Releases

Open release: **0.1.0** ([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.1.0.md)). Next: 0.2.0
([plan](https://github.com/H-Held/lohuwika/blob/dev/docs/RELEASE_0.2.0.md)). Order: cleanup ticket, then open-release
"Must" tickets, then any `ready` ticket.

- 0.1.0 Must: 013, 014, 015, 016, 017, 018. Nice: 012.
- 0.2.0 Must: **020**, 010. Nice: 009, 019.

## Can start now

- 065: cleanup, due (7 tickets since 057, 2026-12-19). Before new feature tickets.
- 066: found by cleanup 065 (2026-12-19).
- 067: found by cleanup 065 (2026-12-19).
- 068: found by cleanup 065 (2026-12-19).
- 062: found by LoHuWiKa#058 (2026-12-15): `serve` refuses the ELF that CI and 018 deliver.
- 047 to 049, 051 to 056: gaps found by the validation suite 045 (merged 2026-12-13); 050 done with 045.
- 027: radio medium (024) on `dev` since 2026-12-11.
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

- 043: needs 018 (Dennis's AI, 2026-12-11). 026: needs 025 (024 done
  2026-12-11) (Henry, 2026-12-11).
- 010: needs LoHuWiKa#043 (draft code for emulator errors) on LoHuWiKa `dev`
  (007 and 008 merged 2026-12-09).

## Stale locks

None.

## Open decisions

None. Closed on 2026-12-09:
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
