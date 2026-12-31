# Ticket archive

| # | Title | Result | Date | Target | Link |
|---|---|---|---|---|---|
| 001 | Rust base | done | 2026-11-29 | dev | [001](001-rust-base/SUMMARY.md) |
| 002 | Licence hygiene check and pinned downloads | done | 2026-12-07 | dev | [002](002-licence-hygiene/SUMMARY.md) |
| 003 | Version info for compatibility checks | done | 2026-12-07 | dev | [003](003-version-info/SUMMARY.md) |
| 004 | E0 protocol endpoint in bridge | done | 2026-12-08 | dev | [004](004-protocol-endpoint/SUMMARY.md) |
| 005 | E1 AVR target (ATmega328P, Arduino Uno) with simavr | done | 2026-12-08 | dev | [005](005-avr-simavr/SUMMARY.md) |
| 006 | E2 ESP32-S3 target with QEMU: base, GPIO, LEDC, UART | done | 2026-12-09 | dev | [006](006-esp32-qemu/SUMMARY.md) |
| 007 | E3 STM32 targets (F4 and G0) with Renode | done | 2026-12-09 | dev | [007](007-stm32-renode/SUMMARY.md) |
| 008 | E7 FPGA / RTL target with Verilator | done | 2026-12-09 | dev | [008](008-fpga-rtl/SUMMARY.md) |
| 011 | Cleanup after 001 to 005 | done | 2026-12-08 | dev | [011](011-cleanup/SUMMARY.md) |
| 013 | fetch.sh rejects a destination that ends in a slash | done | 2026-12-11 | dev | [013](013-fetch-trailing-slash/SUMMARY.md) |
| 014 | simavr bridge reads the ELF device name only inside its section | done | 2026-12-11 | dev | [014](014-simavr-deviceinfo-bound/SUMMARY.md) |
| 015 | Endpoint keeps a sample that follows an output event | done | 2026-12-11 | dev | [015](015-sample-after-output-event/SUMMARY.md) |
| 017 | Reply timeout also runs while a frame is partial | done | 2026-12-11 | dev | [017](017-reply-timeout-partial-frame/SUMMARY.md) |
| 024 | Simulated 2.4 GHz radio medium between endpoints | done | 2026-12-11 | dev | [024](024-radio-medium/SUMMARY.md) |
| 016 | Checkpoint and restore when the capability is offered | done | 2026-12-11 | dev | [016](016-checkpoint-capability-state/SUMMARY.md) |
| 029 | Cleanup after 013 to 024 | done | 2026-12-11 | dev | [029](029-cleanup/SUMMARY.md) |
| 023 | Firmware upload simulation: serial bootloader, auto-reset, flash and boot | done | 2026-12-11 | dev | [023](023-esp32-upload-simulation/SUMMARY.md) |
| 021 | ESP32 classic target | done | 2026-12-11 | dev | [021](021-esp32-target/SUMMARY.md) |
| 032 | Radio: tune applies at the node's time | done | 2026-12-11 | dev | [032](032-radio-tune-at-time/SUMMARY.md) |
| 033 | Radio: a closed node hears no later frames | done | 2026-12-11 | dev | [033](033-radio-closed-node/SUMMARY.md) |
| 034 | Radio: positions in range, trace lines kept after a write error | done | 2026-12-11 | dev | [034](034-radio-trace-valid/SUMMARY.md) |
| 035 | Radio config reader: BOM, TOML numbers, line in every value error | done | 2026-12-11 | dev | [035](035-radio-config-reader/SUMMARY.md) |
| 036 | Radio: a carrier touching the band edge does not interfere | done | 2026-12-11 | dev | [036](036-radio-band-edge/SUMMARY.md) |
| 030 | simavr bridge keeps every pending input beyond the simavr timer pool | done | 2026-12-11 | dev | [030](030-simavr-input-timer-pool/SUMMARY.md) |
| 031 | AVR UART: reserved parity mode gives the same format and frame length | done | 2026-12-11 | dev | [031](031-avr-uart-reserved-parity/SUMMARY.md) |
| 037 | Test value_split_but_completed_in_time_is_accepted fails on slow runners | done | 2026-12-11 | dev | [037](037-flaky-split-value-test/SUMMARY.md) |
| 041 | AVR UART input: frame length for every format, not only 8N1 | done | 2026-12-11 | dev | [041](041-avr-uart-input-frame-length/SUMMARY.md) |
| 042 | simavr 1.7 UART counts a parity bit for every frame | done | 2026-12-11 | dev | [042](042-simavr-uart-parity-bit/SUMMARY.md) |
| 038 | ESP32-S3: GPIO32 to GPIO48 as plain outputs are reported | done | 2026-12-11 | dev | [038](038-esp32s3-gpio-bank1-outputs/SUMMARY.md) |
| 040 | ESP32-S3: UART1 messages carry the pins of the GPIO matrix routing | done | 2026-12-11 | dev | [040](040-uart1-pin-routing/SUMMARY.md) |
| 039 | After lohuwika-emu upload QEMU ends with EMU010 instead of booting the new firmware | done | 2026-12-11 | dev | [039](039-upload-hard-reset-boots/SUMMARY.md) |
| 022 | ESP32 and ESP32-S3 memory: RAM, SRAM, PSRAM, flash sizes and usage report | done | 2026-12-11 | dev | [022](022-esp32-memory-model/SUMMARY.md) |
| 044 | ESP32: a write to a GPIO the chip does not have ends the session | done | 2026-12-11 | dev | [044](044-esp32-missing-pin-write/SUMMARY.md) |
| 045 | ESP32 and ESP32-S3 validation suite against the datasheets | done | 2026-12-13 | dev | [045](045-esp32-validation-suite/SUMMARY.md) |
| 050 | Flash wear: erase limit per sector, warning or error | done | 2026-12-13 | dev | [050](050-flash-wear-model/SUMMARY.md) |
| 058 | CI red since 045: QEMU tests run where no QEMU is | done | 2026-12-14 | dev | [058](058-ci-red-validation-tests/SUMMARY.md) |
| 057 | Cleanup after 023 to 050 (19 tickets since 029) | done | 2026-12-14 | dev | [057](057-cleanup/SUMMARY.md) |
| 055 | `mem`: refuse an ESP32 ELF with an ESP32-S3 module | done | 2026-12-14 | dev | [055](055-mem-chip-check/SUMMARY.md) |
| 028 | Endpoints send `power` messages: ESP32, ESP32-S3, STM32, AVR | done | 2026-12-14 | dev | [028](028-power-state-events/SUMMARY.md) |
| 025 | Wi-Fi on ESP32 and ESP32-S3: station and access point on the simulated medium | done | 2026-12-14 | dev | [025](025-esp32-wifi/SUMMARY.md) |
| 046 | Every GPIO of ESP32 and ESP32-S3 offers mode `in` | done | 2026-12-14 | dev | [046](046-esp32-gpio-inputs/SUMMARY.md) |
| 020 | ESP32-S3 demo firmware for the product example | done | 2026-12-14 | dev | [020](020-esp32s3-demo-firmware/SUMMARY.md) |
| 059 | `mem`: link map region outside the chip windows hangs | done | 2026-12-19 | dev | [059](059-mem-map-region-hang/SUMMARY.md) |
| 061 | Runtime memory report: cut over-long line is read as a report | done | 2026-12-19 | dev | [061](061-mem-runtime-long-line/SUMMARY.md) |
| 060 | Upload: bytes sent again after a rollback keep 115200 baud | done | 2026-12-19 | dev | [060](060-upload-resend-baud/SUMMARY.md) |
| 065 | Cleanup after 020 to 061 (7 tickets since 057) | done | 2026-12-19 | dev | [065](065-cleanup/SUMMARY.md) |
| 067 | Wi-Fi NAT: TCP flow to a silent firmware never ends | done | 2026-12-19 | dev | [067](067-nat-silent-firmware/SUMMARY.md) |
| 066 | Wi-Fi: station cannot join when the own access point uses another channel | done | 2026-12-19 | dev | [066](066-wifi-apsta-other-channel/SUMMARY.md) |
| 062 | ESP32-S3 demo firmware: delivered ELF cannot be started | done | 2026-12-19 | dev | [062](062-esp32s3-elf-firmware/SUMMARY.md) |
| 012 | Protocol trace: record every message, replay as test | done | 2026-12-19 | dev | [012](012-protocol-trace/SUMMARY.md) |
| 010 | Emulator errors as `bye` with the new draft code | done | 2026-12-19 | dev | [010](010-emulator-error-bye/SUMMARY.md) |
| 069 | Cleanup after 067 to 010 (5 tickets since 065) | done | 2026-12-19 | dev | [069](069-cleanup/SUMMARY.md) |
| 049 | `serve --module`: refuse the pins the module uses for flash and PSRAM | done | 2026-12-19 | dev | [049](049-module-reserved-pins/SUMMARY.md) |
| 048 | ESP32 target: `EN` input and strapping pins 0, 2, 5, 12, 15 | done | 2026-12-19 | dev | [048](048-esp32-en-strapping/SUMMARY.md) |
| 051 | Flash sector erase takes real time | done | 2026-12-19 | dev | [051](051-flash-erase-time/SUMMARY.md) |
| 054 | Panic with reboot: keep the panic text before QEMU ends | done | 2026-12-19 | dev | [054](054-panic-text-before-reset/SUMMARY.md) |
| 064 | ESP32 and ESP32-S3: radio states as `power` messages | done | 2026-12-19 | dev | [064](064-esp32-radio-power-states/SUMMARY.md) |
| 071 | Cleanup after 049 to 064 (5 tickets since 069) | done | 2026-12-19 | dev | [071](071-cleanup/SUMMARY.md) |
| 072 | ESP32, ESP32-S3: EN low turns the simulated Wi-Fi off | done | 2026-12-19 | dev | [072](072-wifi-en-low/SUMMARY.md) |
| 047 | ADC, DAC and touch pins on ESP32 and ESP32-S3 (ADC done, DAC and touch: 074) | done | 2026-12-19 | dev | [047](047-esp32-analog-pins/SUMMARY.md) |
| 074 | ESP32, ESP32-S3: DAC outputs and touch pins | done | 2026-12-31 | dev | [074](074-esp32-dac-touch/SUMMARY.md) |
| 075 | ESP32, ESP32-S3: DMA ADC, S3 calibration, ADC2 with Wi-Fi | done | 2026-12-20 | dev | [075](075-esp32-adc-rest/SUMMARY.md) |
| 027 | Bluetooth Low Energy on ESP32 and ESP32-S3: advertising, scan, GATT | done | 2026-12-20 | dev | [027](027-esp32-ble/SUMMARY.md) |
| 026 | ESP-NOW between simulated ESP32 nodes | done | 2026-12-20 | dev | [026](026-esp32-espnow/SUMMARY.md) |
| 076 | Cleanup after 026 to 075 (5 tickets since 071) | done | 2026-12-20 | dev | [076](076-cleanup/SUMMARY.md) |
| 077 | EN low during a Bluetooth LE frame turns the radio off at once | done | 2026-12-20 | dev | [077](077-ble-en-low/SUMMARY.md) |
| 082 | `gpio_in` example does not build, CI red on `dev` | done | 2026-12-22 | dev | [082](082-gpio-in-example-build/SUMMARY.md) |
| 081 | Bug: Renode platform files found only in the working directory | done | 2026-12-24 | dev | [081](081-renode-scripts-lookup/SUMMARY.md) |
| 053 | ESP32-S3 CCOUNT at the CPU clock (240 MHz) | done | 2026-12-25 | dev | [053](053-esp32s3-ccount-clock/SUMMARY.md) |
| 078 | Chip matrix file: pins × functions, memory, non-volatile storage | done | 2026-12-25 | dev | [078](078-chip-matrix-format/SUMMARY.md) |
| 052 | UART TX FIFO with back-pressure: printf blocks, no EMU015 at 1024 bytes | done | 2026-12-25 | dev | [052](052-uart-tx-backpressure/SUMMARY.md) |
| 083 | Cleanup after 053 to 082 (5 tickets since 076) | done | 2026-12-25 | dev | [083](083-cleanup/SUMMARY.md) |
| 009 | AVR target: `pwm` message for timer PWM, notice for long edge-only runs | done | 2026-12-25 | dev | [009](009-avr-pwm-message/SUMMARY.md) |
| 068 | fetch-verilator.sh: build fails with flex 2.7.20 (yyread defined twice) | done | 2026-12-25 | dev | [068](068-verilator-flex-yyread/SUMMARY.md) |
| 063 | ESP32-S3: light sleep and deep sleep run and are reported as `power` | done | 2026-12-25 | dev | [063](063-esp32s3-light-sleep/SUMMARY.md) |
| 079 | Run every pin function of the matrix (esp32, esp32s3) | done | 2026-12-25 | dev | [079](079-pin-function-matrix-run/SUMMARY.md) |
| 084 | Chip matrix loader: wrong checks for large numbers | done | 2026-12-25 | dev | [084](084-matrix-number-checks/SUMMARY.md) |
| 080 | Memory limits and NVS retention per matrix (esp32, esp32s3) | done | 2026-12-25 | dev | [080](080-memory-nvs-matrix/SUMMARY.md) |
| 092 | Test: NVS rewrite test times out under machine load | done | 2026-12-25 | dev | [092](092-nvs-test-wall-timeout/SUMMARY.md) |
| 056 | Instruction timing: documented error bounds of 4 ns per instruction (esp32, esp32s3) | done | 2026-12-25 | dev | [056](056-instruction-timing/SUMMARY.md) |
| 085 | `serve --module` offers pads that have no module pin | done | 2026-12-25 | dev | [085](085-module-pads-without-pin/SUMMARY.md) |
| 070 | AVR without `pwm`: wrong or missing PWM edges of simavr | done | 2026-12-25 | dev | [070](070-avr-edge-mode-pwm-faults/SUMMARY.md) |
| 073 | ESP32-S3: light and deep sleep turn the simulated Wi-Fi off | done | 2026-12-25 | dev | [073](073-wifi-sleep/SUMMARY.md) |
| 093 | Cleanup after 009 to 084 (5 tickets since 083) | done | 2026-12-25 | dev | [093](093-cleanup/SUMMARY.md) |
| 091 | ESP32-S3: the first light sleep with timer wake-up is 1 % short | done | 2026-12-25 | dev | [091](091-first-light-sleep-short/SUMMARY.md) |
| 086 | ESP32, ESP32-S3: internal pull-up of the pads | done | 2026-12-25 | dev | [086](086-esp32-pad-pulls/SUMMARY.md) |
| 087 | ESP32, ESP32-S3: an open-drain output high releases the line | done | 2026-12-25 | dev | [087](087-open-drain-release/SUMMARY.md) |
| 088 | ESP32, ESP32-S3: I2C master signals on the GPIO matrix pins | done | 2026-12-25 | dev | [088](088-i2c-pins/SUMMARY.md) |
| 089 | ESP32, ESP32-S3: SPI2 master transfers and signals on the pins | done | 2026-12-25 | dev | [089](089-spi-master-pins/SUMMARY.md) |
| 094 | ESP32-S3: after a light sleep the CPU runs at 80 MHz instead of its clock | done | 2026-12-30 | dev | [094](094-esp32s3-clock-after-light-sleep/SUMMARY.md) |
| 096 | Cleanup after 091 to 089 (5 tickets since 093) | done | 2026-12-25 | dev | [096](096-cleanup/SUMMARY.md) |
| 090 | ESP32: UART pins through the GPIO matrix | done | 2026-12-25 | dev | [090](090-esp32-uart-matrix/SUMMARY.md) |
| 098 | ESP32, ESP32-S3: 8 and 16 bit access to the SPI2 registers | done | 2026-12-25 | dev | [098](098-esp32-gpspi-sub-word-access/SUMMARY.md) |
| 097 | ESP32, ESP32-S3: I2C write after an address NACK without ack check | done | 2026-12-25 | dev | [097](097-esp32-i2c-nack-without-ack-check/SUMMARY.md) |
| 018 | Prebuilt emulator package for the installer | done | 2026-12-25 | dev | [018](018-prebuilt-emulators/SUMMARY.md) |
| 043 | ESP32 (classic) in the prebuilt package: ROM lookup like ESP32-S3 | done | 2026-12-25 | dev | [043](043-esp32-rom-in-package/SUMMARY.md) |
| 099 | Cleanup after 090 to 043 (5 tickets since 096) | done | 2026-12-26 | dev | [099](099-cleanup/SUMMARY.md) |
| 101 | package.ps1: Python probe stops the script under Windows PowerShell 5.1 | done | 2026-12-31 | dev | [101](101-package-ps1-python-probe/SUMMARY.md) |
| 102 | package.ps1: x86_64 check also passes on Windows ARM64 | done | 2026-12-31 | dev | [102](102-package-ps1-x64-check/SUMMARY.md) |
| 103 | AVR package tests: "Text file busy" when two copies start at once | done | 2026-12-26 | dev | [103](103-avr-package-copy-text-busy/SUMMARY.md) |
| 104 | STM32 and RTL tests: same ETXTBSY race as 103 when they start a copied program | done | 2026-12-26 | dev | [104](104-stm32-rtl-copy-text-busy/SUMMARY.md) |
| 105 | Windows and macOS CI red: EMU028 names the wrong cache folder since 099 | done | 2026-12-26 | dev | [105](105-rom-cache-error-path-win-mac/SUMMARY.md) |
| 106 | Cleanup after 094 to 074 | done | 2026-12-31 | dev | [106](106-cleanup/SUMMARY.md) |
| 107 | ESP32: RTC IO settings survive a core reset | done | 2026-12-31 | dev | [107](107-esp32-rtc-io-core-reset/SUMMARY.md) |
