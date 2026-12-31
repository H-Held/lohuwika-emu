# Changelog

Style: Keep a Changelog. Every entry ends with its version impact: `(X)`, `(Y)`
or `(Z)`. Rules: [docs/WORKFLOW.md](docs/WORKFLOW.md#versions).

## [Unreleased]

### Added

- DAC and touch pins (emu#074): the static DAC output of the ESP32 (GPIO25,
  GPIO26) reaches the engine as `analog` (capability and pin mode `dac`);
  `edge` on a pin with mode `touch` sets the touch count that the firmware of
  `esp32` and `esp32s3` reads. The cosine generator and DMA output are
  `EMU017`. See `docs/dac-touch.md`. (Y)
- Prebuilt package (emu#018): `scripts/package.sh` (Linux x86_64, Ubuntu
  22.04, bundled libraries) and `scripts/package.ps1` (Windows x86_64, QEMU
  cross-built with MinGW-w64 by `scripts/build-qemu-windows.sh`), each with
  emulators, examples, licences, sources and `manifest.json`; programs and
  data found relative to the program; Renode platform files as `renode/`
  next to the program, the demo flash image next to its ELF. (Y)
- `esp32` in the package (emu#043): its two ROM images come from
  `ESP32_ROM_PATH`, `ESP32_ROM_APP_PATH`, `downloads/esp32/rom/`, the cache
  or a checked download at the first start, as the ESP32-S3 ROM (`EMU028`);
  `list-targets` shows `esp32 available` with QEMU alone; the packages ship
  `examples/esp32/`. (Z)
- Matrix run (emu#079): firmware `examples/<chip>/matrix` (`esp32`,
  `esp32s3`) runs every function of the chip matrix on every pin it lists;
  `cli/tests/esp32/matrix.rs` drives and measures the pins and prints
  `matrix: <chip>: <n> cells, <m> pass, <i> ignored, <k> not run`. Gaps:
  emu#086 to emu#090. See `docs/esp32-matrix-run.md`. (Z)
- Shared agent workflow, product plan, ticket and decision system. (Z)
- Rust workspace: target list, adapter interface, scripted test
  microcontroller, `lohuwika-emu list-targets` and `demo`. (Y)
- Licence hygiene check `lohuwika-emu-hygiene` (HYG001 to HYG009) in every
  `cargo test`; `scripts/fetch.sh` and `scripts/fetch.ps1` for downloads with
  pinned SHA-256; external programs table in `THIRD_PARTY.md`. (Z)
- `lohuwika-emu --version --json` (name, version, protocol range) and README
  compatibility table, checked by tests. (Y)
- `lohuwika-emu serve`: endpoint of the draft protocol 0 (LoHuWiKa
  `docs/protocol/DRAFT.md`) for the scripted target over TCP, Unix socket or
  Windows named pipe, CBOR or JSON lines; child process helper (`EMU008` to
  `EMU010`); `EMU027` for a connection closed without `bye`. (Y)
- Target `atmega328p` (ATmega328P, Arduino Uno) in simavr 1.7: bridge
  program `simavr/bridge.c` (GPL-3.0-or-later), `serve --firmware` (HEX or
  ELF), GPIO edges, UART (`uart`), ADC (`sample`/`value`, endpoint state
  `running`), inputs; `scripts/fetch-avr.sh`, `scripts/build-examples-avr.sh`,
  example firmware in `examples/avr/`; `list-targets` status `not built`;
  `EMU011` to `EMU015`. (Y)
- Target `esp32s3` (ESP32-S3) in Espressif QEMU 9.2.2 with patches and device
  hooks in `qemu/` (GPL-2.0-or-later): hook ABI `bridge/include/lohuwika_emu.h`,
  GPIO edges, LEDC as `pwm` (or edges without agreed `pwm`), UART with bit
  time, inputs; deterministic core turns under `-icount`;
  `scripts/fetch-esp32.sh`, `scripts/build-qemu.sh`,
  `scripts/build-examples-esp32.sh`, ESP-IDF examples in `examples/esp32s3/`;
  `EMU016` to `EMU018`, `EMU010` also during the run. (Y)
- Target `esp32` (ESP32) in the same QEMU: patch `0006` and hooks
  `qemu/hooks/lohuwika_esp32_ledc.c` (high and low speed LEDC as `pwm`),
  `qemu/hooks/lohuwika_esp32_uart.c` (UART0 to UART2 with bit time); pins
  GPIO0 to GPIO39 as in ESP-IDF, `out` on input-only GPIO34 to GPIO39 is
  `P0010`; ROM images by `scripts/fetch-esp32-rom.sh` (pinned SHA-256,
  never committed or shipped); examples in `examples/esp32/`; the QEMU
  bridge queues up to 1024 UART TX bytes (was 256). (Y)
- Targets `stm32f4` (STM32F407) and `stm32g0` (STM32G071) in Renode 1.17.1:
  own platform files, timer, ADC and USART models and a TCP endpoint in
  `renode/` (GPL-2.0-or-later), `serve --firmware` (ARM ELF), GPIO and timer
  edges, ADC (`sample`/`value`), UART with line time, inputs;
  `scripts/fetch-stm32.sh`/`.ps1`, `scripts/build-examples-stm32.sh`,
  examples with own register header, startup and linker scripts in
  `examples/stm32/`; `EMU019` to `EMU022`, `EMU017` for unmodelled STM32
  registers. `rtl_verilator` (emu#008) listed as planned; `list-targets`
  columns as wide as their entries. (Y)
- Target `rtl_verilator` (RTL design in Verilator 5.054, Linux; `planned` on
  Windows and macOS):
  `serve --design <file.v> --pins <file> --clock-hz <n>`, pins file with
  `in`, `out` and `clock` lines, driver program `fpga/driver.cpp`
  (GPL-2.0-or-later) built per design into `downloads/rtl-cache/`, clock
  driven in whole ps, inputs at the next clock edge; examples
  `examples/rtl/blink.v` and `echo.v`; `scripts/fetch-verilator.sh`;
  `EMU023` to `EMU026`. (Y)
- Simulated 2.4 GHz radio medium, library `lohuwika_emu_bridge::radio`
  (emu#024): `[radio]` config in the co-simulation file (nodes, walls,
  router and microwave interferers), Wi-Fi 1..13 and BLE 0..39 channels,
  log-distance path loss with walls, SINR collisions and interference,
  seeded random loss, delivery by node horizon, JSON-lines trace with schema;
  `docs/radio.md`; `EMU060` to `EMU069`. (X)
- `esp32s3` upload simulation (emu#023): pin `EN` and strapping inputs
  (`GPIO0`, `GPIO3`, `GPIO45`, `GPIO46`; ROM download mode), QEMU patch
  0005, line command `input`; `serve --serial` (USB-UART bridge with pins
  `DTR`, `RTS`); `lohuwika-emu upload <image> --port <address> [--baud <n>]`
  (ESP ROM bootloader protocol in simulated time, MD5 check, hard reset);
  example `examples/esp32s3-upload/`; `EMU050` to `EMU055`. Power-on boot
  mode is now `0x8` (GPIO0 pull-up), flash writes stay in the run. (Y)
- ESP32 and ESP32-S3 memory (emu#022): module table
  `bridge/data/esp32-modules.txt`, `lohuwika-emu modules [--json]`;
  `serve --module <name>` runs QEMU with the module's flash (image padded)
  and PSRAM size (quad or octal); `lohuwika-emu mem <elf> --module <name>`
  reports used and free bytes per region as `idf.py size` and the app
  partition; runtime report (heap and main stack high-water marks) from the
  ESP-IDF component `examples/components/lohuwika_mem` with
  `serve --module` or `--mem-report <file>`; example `mem`;
  `docs/memory.md`; `EMU040` to `EMU044`. (Y)
- Wi-Fi for `esp32` and `esp32s3` on the radio medium (emu#025):
  `serve --radio <cosim.toml> [--radio-node <id>]`, simulated access points
  `[[radio.ap]]` (open or WPA2-PSK, DHCP, ARP, ping, user-mode NAT for TCP
  and UDP), 802.11 MAC in the bridge (scan, join, 4-way handshake, ACK and
  retries, rate by RSSI, beacon timeout, ESP-IDF disconnect reasons);
  `esp_wifi` shim component `examples/components/esp_wifi/` over the QEMU
  device `lohuwika-wifi` (patch 0013, line `wifi <ps> <hex>`, hook ABI
  `lohuwika_emu_wifi_tx`); example `examples/esp32s3-wifi-http/`;
  `Medium::set_position`; `docs/wifi.md`; `EMU070` to `EMU072`. (Y)
- Power states (emu#028): message `power` (LoHuWiKa DRAFT.md 9.14) with the
  capability `power` in `hello` of all endpoints with a CPU; held after the
  horizon with its time. simavr: `SLEEP` with SMCR.SM; Renode STM32: WFI,
  SLEEPDEEP, PWR stop/standby (G0 stop0/stop1/shutdown), RCC core clock;
  QEMU: WAITI idle and wake-up of core 0, ESP32-S3 CPU clock (patch 0010,
  ABI function `lohuwika_emu_power`, line command `power <0|1>`); script
  statement `power`; example firmware `examples/avr/sleep.c`,
  `examples/stm32/power.c`, `examples/esp32s3/power`; trace files
  `cli/tests/traces/*.power`; `docs/power.md`. (Y)
- ESP32 and ESP32-S3 validation suite (emu#045): own datasheet pin table
  checked against both targets and all 20 modules, example firmware
  `validate` with run-time tests (heap, memory fill, NVS, ISR and printf,
  compute limits, boot, Wi-Fi); gaps as ignored tests with tickets 046 to
  056; `docs/esp32-validation.md`, `docs/esp32-validation-runtime.md`. (Z)
- Flash wear limit per test (emu#050): `serve --flash-endurance <cycles>`
  and `--flash-endurance-action warn|error` on `esp32`, `esp32s3`; erases
  counted per 4 KiB sector (hook `lohuwika_emu_flash_erase`, QEMU patch
  0012); `EMU045` warning, `EMU046` error. (Y)
- ESP32-S3 demo firmware for the product example (emu#020):
  `examples/esp32s3/demo`, GPIO2 toggles every 1 ms, UART0 `tick <n>` every
  10 ms, rising edge on GPIO4 sends `btn`; built by
  `scripts/build-examples-esp32.sh`, ELF also as
  `downloads/examples/esp32s3/esp32s3-demo.elf`. GPIO4 input waits for
  emu#046 (tests ignored until then). (Y)
- Every GPIO of `esp32` and `esp32s3` offers mode `in` (emu#046): input
  edges reach `GPIO_IN`/`GPIO_IN1` and GPIO interrupts (rising, falling,
  any edge, low and high level; QEMU patch 0014); ESP32 GPIO34 to GPIO39
  offer `in` only. Example firmware `examples/<chip>/gpio_in`. (Y)
- Protocol trace: `serve --trace <file>` (`--trace-wall`,
  `--trace-max-msg-bytes`), `lohuwika-emu replay` and `lohuwika-emu trace
  stats`; library module `trace`; `EMU030` to `EMU032`, `EMU034`; format in
  `docs/trace.md`. (Y)
- Target `esp32`: pin `EN` and strapping pins GPIO0, 2, 4, 5, 12, 15 latched
  at its rising edge: ROM download mode, flash boot, `EMU050` for GPIO12 high
  (1.8 V flash supply). The ROM log says `boot:0x13` instead of `boot:0x12`.
  Run `sh scripts/build-qemu.sh` again (patch `0015`, emu#048). (Y)
- Targets `esp32`, `esp32s3`: a flash erase takes the typical time of the
  chip (4 KiB 45 ms, 32 KiB 120 ms, 64 KiB 150 ms) instead of about 0.1 ms.
  NVS, OTA and `upload` take longer in simulated time. Run
  `sh scripts/build-qemu.sh` again (patch `0016`, emu#051). (Y)
- Targets `esp32`, `esp32s3`: when the firmware resets the chip (panic with
  reboot, `esp_restart`, watchdog), UART text that still waits for the line is
  sent before the session ends with `EMU010`. Run
  `sh scripts/build-qemu.sh` again (patch `0017`, emu#054). (Y)
- Targets `esp32`, `esp32s3` with `--radio`: `power` messages of `domain`
  `radio` (`off`, `rx`, `tx` per frame) when the engine agreed `power`
  ([docs/power.md](docs/power.md), emu#064). (Y)
- Targets `esp32` and `esp32s3`: one-shot ADC (emu#047). The pins of ADC1 and
  ADC2 offer mode `adc`, the endpoint offers `sample`; firmware reads the node
  voltage of the engine. Needs a new QEMU build (`scripts/build-qemu.sh`).
  Firmware that converts a pin without a mapped node ends with `EMU012`
  (before: it hung). See `docs/adc.md`. (Y)
- Targets `esp32` and `esp32s3`: ADC with DMA (`adc_continuous`); `esp32s3`:
  calibration values in the eFuses when a pin is mapped as `adc`; `esp32`: ADC2
  returns `ESP_ERR_TIMEOUT` while Wi-Fi runs (emu#075). Needs a new QEMU build
  (`scripts/build-qemu.sh`). See `docs/adc.md`. (Y)
- Bluetooth LE on `esp32` and `esp32s3` (emu#027): simulated controller (HCI,
  link layer: advertising, scan, connection, retransmission, supervision
  timeout) on the radio medium for the unchanged NimBLE host of ESP-IDF;
  transport component `examples/components/lohuwika_ble/` over a second mailbox
  of `lohuwika-wifi`; simulated phones `[[radio.ble_central]]` with script and
  log; example `examples/esp32s3-ble-sensor/`; `docs/ble.md`; `EMU080` to
  `EMU084`. Needs a new QEMU build (`sh scripts/build-qemu.sh`). (Y)
- ESP-NOW on `esp32` and `esp32s3` (emu#026): `esp_now_*` API of ESP-IDF
  (version 1, 250 bytes) in the `esp_wifi` shim, acknowledge and repeats on the
  radio medium; further boards with their own firmware in one `serve`
  (`[[radio.board]]`, also for Wi-Fi and Bluetooth LE); `esp_wifi_set_channel`,
  `esp_wifi_get_channel`; examples `examples/espnow-pair/`; `EMU073`, `EMU074`.
  An idle station now listens on one channel (1), no longer on all. (Y)
- Chip matrix files `bridge/data/matrix/esp32.toml` and `esp32s3.toml`
  (emu#078): every GPIO with its functions, memory, NVS in flash, ADC, LEDC,
  default UART pins and modules, each entry with its datasheet or ESP-IDF
  source; loader `lohuwika_emu_bridge::matrix` with schema check, `EMU090`
  `matrix <file>: <field>: <reason>`; format in `docs/chip-matrix.md`, rule for
  new chips in `docs/TESTING.md`. (Y)
- Memory limits and NVS retention per chip matrix (emu#080): firmware
  `examples/<chip>/memory` (`sh scripts/build-examples-esp32.sh` builds
  `memory.bin`, `esp32s3/memory/octal.bin`) and tests
  `cli/tests/esp32/memory_matrix.rs` on every module of the matrix: RAM,
  PSRAM and flash boundaries, heap totals against the matrix, NVS after an EN
  reset, NVS full, random NVS sequence with seed; doc
  `docs/esp32-memory-matrix.md`. No emulator change. (Z)
- Target `esp32s3`: the cycle counter (CCOUNT) runs at the CPU clock the
  firmware selects (240 MHz) instead of 40 MHz. Waits counted in cycles have
  their real length; the firmware starts after about 32 ms instead of 41 ms.
  Run `sh scripts/build-qemu.sh` again (patch `0018`, emu#053). (Y)
- Targets `esp32`, `esp32s3`: the UART TX FIFO (128 bytes) empties at the
  line rate. `printf` waits for room as on the chip, output of an ISR mixes
  in, long output no longer ends the session with `EMU015`; firmware with the
  ESP-IDF log level INFO boots. A start with much output takes longer. Run
  `sh scripts/build-qemu.sh` again (patch `0019`, emu#052). (Y)
- `upload`: 50 ms pause after a failed `SYNC` attempt, as esptool. Without it
  every attempt could miss the 2 ms in which the ROM listens to UART0
  (`EMU051`, emu#052). (Z)
- Target `atmega328p`: capability `pwm`, one message per change of a timer PWM
  instead of every edge; option `serve --pwm-notice-edges`, notice `EMU035`
  for long runs without `pwm`. Run `sh scripts/fetch-avr.sh` again: the new
  version needs the new bridge program (emu#009). (Y)
- Target `esp32s3`: light sleep and deep sleep (`esp_light_sleep_start`,
  `esp_deep_sleep_start`) with wake-up by timer, GPIO level or EXT1, reported
  as `power` states `light_sleep` and `deep_sleep`; before, the firmware hung.
  Example `examples/esp32s3/sleep`. Needs a new QEMU build
  (`sh scripts/build-qemu.sh`) (emu#063). (Y)

### Changed

- Cleanup after emu#013 to 024 (emu#029): simavr bridge decodes `UCSR0C`
  once, test helpers in the AVR and fetch tests; no behaviour change. Review
  report `docs/reviews/2026-12-11-029-cleanup.md`, bug tickets 030 to 036.
  (Z)
- Cleanup after emu#021 to 050 (emu#057): upload host counts its data
  blocks once; no behaviour change. Review report
  `docs/reviews/2026-12-14-057-cleanup.md`, bug tickets 059 to 061. (Z)
- Cleanup after emu#020 to 061 (emu#065): shared helpers for hex, JSON strings
  and UART frame bits; no behaviour change. Review report
  `docs/reviews/2026-12-19-065-cleanup.md`, bug tickets 066 to 068. (Z)
- Test `missing_rom_is_emu028` (esp32) sets the cache variable of each
  system, so it passes on macOS and Windows (emu#105); no product change.
  (Z)
- Cleanup after emu#094, 101 to 105, 074 (emu#106): shared helpers for the
  program copy of the tests and the pins a module takes; no behaviour
  change. Review report `docs/reviews/2026-12-31-106-cleanup.md`, bug ticket
  107. (Z)
- Cleanup after emu#090, 098, 097, 018, 043 (emu#099): shared helpers of the
  package tests, one "no cache folder" text in the ROM lookup, docs of the
  Windows package; no behaviour change. Review report
  `docs/reviews/2026-12-26-099-cleanup.md`, bug tickets 101 to 103. (Z)
- An emulator error after the client connected (example `EMU012`) is sent to
  the engine as `bye` `P0014` `endpoint error: <EMU code>: <message>` before
  the connection closes (before: closed without a reason). Stderr and exit
  code unchanged. (Y)
- `serve --module` (esp32, esp32s3): pins the module uses for flash and PSRAM
  offer no mode; mapping one is `P0010` with the module name (emu#049). (Y)
- ESP32 and ESP32-S3 instruction timing (emu#056): error bounds documented
  in `docs/esp32-validation-runtime.md`, section "Instruction timing: error
  bounds". The timing stays at 4 ns per instruction (`-icount shift=2`); gap
  G8 stays open. (Z)

### Fixed

- `scripts/package.ps1` (emu#101, emu#102): under Windows PowerShell 5.1 a
  `python` that fails with a text on stderr (alias of the Microsoft Store) is
  skipped and `py -3` is tried; before, the script stopped there. On Windows
  ARM64 it stops with `only x86_64 is supported`, also in an x64 PowerShell;
  before, it built a package with the wrong name. (Z)
- Target `esp32s3` (emu#094): after a light sleep the firmware runs at the
  clock it had before (160 MHz by default), not at 80 MHz. QEMU patch `0026`:
  `SYSTEM_SYSCLK_CONF` and `SYSTEM_CPU_PER_CONF` read the fields the firmware
  wrote. The boot is about 56 us longer: ESP-IDF now calibrates the BBPLL
  when it leaves the crystal. Needs a new QEMU build
  (`sh scripts/build-qemu.sh`). (Z)
- STM32 and RTL package tests (emu#104): `cli/tests/stm32.rs` and
  `cli/tests/rtl.rs` write their program copy with `copy_program` of emu#103,
  now shared in `cli/tests/common/`, so they cannot fail with `Text file busy`
  (`ETXTBSY`); new stress tests `program_copy_starts_while_other_threads_spawn`
  in both. Tests only, no product change. (Z)
- AVR package tests (emu#103): `cli/tests/avr.rs` no longer fails with
  `Text file busy` (`ETXTBSY`) when other test threads start programs while
  the program copy is written. On Linux `cp` writes the copy, so no child
  of the test process holds it open; new stress test
  `package_copy_starts_while_other_threads_spawn`. Tests only, no product
  change. (Z)
- ESP32, ESP32-S3 (emu#097): I2C master edge cases. After an address NACK
  with ack check off, the rest of the `WRITE` goes out as data bytes that
  no device takes; before, a data byte such as 0x90 addressed the ESP32's
  `tmp105`. A command that adds no line change after `END` keeps SCL and
  SDA at their levels. The ESP32 stop hold time uses all 14 bits. QEMU
  patch `0027`; run `sh scripts/build-qemu.sh` again. Test firmware
  `examples/esp32/i2c_wire`, tests `cli/tests/esp32/i2c_wire.rs`. (Z)
- ESP32, ESP32-S3 (emu#098): 8 and 16 bit writes to the SPI2 registers
  change only their bytes; reads of that size give their bytes. Before, a
  byte write to `W0 + 1` overwrote the whole word. QEMU patch `0028`; run
  `sh scripts/build-qemu.sh` again. Test firmware `examples/esp32-spi-bytes`
  (image `spi_bytes`). (Z)
- ESP32 (emu#090): UART0, UART1 and UART2 pins follow the GPIO matrix, as
  emu#040 for the ESP32-S3. `uart` outputs carry the routed TX pins (the
  IO_MUX pin when not routed); a `uart` input on any GPIO reaches the UART
  whose RX takes from it, else `EMU013` once per pin, instead of `P0010`.
  UART0 can move off GPIO1 and GPIO3. QEMU patch `0029`. The `uart-tx`,
  `uart-rx` cells and all cells of GPIO1 and GPIO3 of the matrix run pass. (Z)
- ESP32, ESP32-S3 (emu#089): SPI2 master transfers end. SCLK, MOSI and CS
  come out on the pads of the GPIO matrix at the rate of `SPI_CLOCK`, MISO
  is read from its pad; then the done bit and its interrupt. A pad that the
  GPIO matrix gives the signal of a peripheral without a model is no longer
  driven by its `GPIO_ENABLE` bit. QEMU patch `0028`; run
  `sh scripts/build-qemu.sh` again. The `spi-out` and `spi-in` cells of the
  matrix run pass. (Z)
- ESP32, ESP32-S3 (emu#087): an open-drain output 1 releases the line;
  `GPIO_IN` reads the engine's level (wired AND), not the pad's own 1. QEMU
  patch `0025`. The `open-drain` cells of the matrix run pass. Matrix
  firmware command `push-pull <0|1>` reads a push-pull output back. (Z)
- ESP32, ESP32-S3 (emu#088): an I2C master drives SCL and SDA on its GPIO
  matrix pins: start, bits, acknowledge clocks and stop at the timing of
  its registers (100 kHz probe: 10 us per clock). The ESP32-S3 machine has
  I2C0 and I2C1 now (no device on the bus). Interrupts and `BUS_BUSY`
  follow the wire. QEMU patch `0027`. The `i2c` cells of the matrix run
  pass. (Z)
- ESP32, ESP32-S3 (emu#086): an input pad that the engine has not driven
  reads 1 with the internal pull-up on, on every pad with a pull resistor.
  QEMU patch `0024`: ESP32-S3 IO_MUX in the GPIO model, ESP32 RTC IO pull
  bits for the RTC pads. The `pull-up` cells of the matrix run pass. (Z)
- Target `esp32s3`: after a light sleep the CPU runs 133 us later, the switching
  time that ESP-IDF subtracts from every light sleep. The first light sleep with
  a 50 ms timer wake-up was 49495 us long in esp_timer (1 % short), now 49628 us;
  the next ones 49995 us instead of 49863 us. A GPIO wake-up ends the sleep
  442 us after the edge instead of 309 us. QEMU patch
  `qemu/patches/0023-esp32s3-light-sleep-wake-time.patch`; run
  `sh scripts/build-qemu.sh` again (emu#091). (Z)
- Target `esp32s3` with `--radio`: light and deep sleep turn the simulated
  Wi-Fi and Bluetooth LE radio off, also without an agreed `power`. Deep sleep
  is as `EN` low; in a light sleep the radio sends and takes nothing until
  the wake-up, so a sleep over 6 s ends a link with reason 200. Before, the
  station stayed connected and an access point went on with its beacons.
  QEMU reports sleep changes as `sleep <t> <state>` lines (hook ABI 1,
  `lohuwika_emu_sleep`): run `sh scripts/build-qemu.sh` again. Example
  `examples/esp32s3-wifi-sleep` (`wifi_sleep.bin`) (emu#073). (Z)
- `atmega328p` without agreed `pwm` (emu#070): timer PWM edges come from the
  timer model of emu#009, not from simavr 1.7. Fixed: pin low at `OCRnx` =
  TOP, no edges in phase correct modes with fixed TOP, period `TOP + 1`
  instead of `2 * TOP` in phase correct modes with TOP in `ICR1` or `OCRnA`,
  `PORTx` writes on a timer pin, edges up to 3 cycles late. With `pwm`, the
  extra edge of simavr at the start of a phase correct PWM is gone. Users
  must run `sh scripts/fetch-avr.sh` again. (Z)
- `serve --module` no longer offers pads the module has no pin for
  (`not_led_out` of the chip matrix: ESP32 GPIO37, GPIO38; ESP32-S3-WROOM-1
  GPIO33, GPIO34, without PSRAM GPIO26). `pinmap` refuses them with `P0010`
  `invalid value for 'pin' in 'pinmap': <pin> has no pin on module
  '<module>'` (emu#085). (Z)
- `scripts/fetch-verilator.sh` builds Verilator with flex 2.7.20 (Arch
  Linux): `yyread()` is added only when `FlexLexer.h` declares it and flex
  does not generate it; before, the build failed with `FETCH005` (emu#068). (Z)
- `esp32` target: GPIO20 is no longer offered; the ESP32 has 34 GPIOs
  (ESP32 Series Datasheet v5.3), so `pinmap` with GPIO20 is `P0002`
  (emu#078). (Y)
- `serve --module`: ESP32-WROOM-32E modules with PSRAM take only GPIO16 (GPIO17
  is free); ESP32-S3 modules without PSRAM leave GPIO26 free, with PSRAM
  GPIO26 is reported as used by the PSRAM instead of the flash (emu#078). (Z)
- Targets `stm32f4`, `stm32g0`: the Renode platform files are found in
  `LOHUWIKA_EMU_RENODE_SCRIPTS`, else in `renode/` next to the program, else
  in `renode/` in the working directory; before, only the working directory
  was searched. No hit: `EMU091` with the searched folders (emu#081). (Z)
- Example `gpio_in` (`esp32`, `esp32s3`) builds without the Bluetooth component; a failed
  example build prints the end of its log (emu#082). (Z)
- Targets `esp32`, `esp32s3` with `--radio`: `EN` low during a Bluetooth LE
  frame turns the radio off at once; before, the `radio` state stayed `tx` to
  the end of the frame (emu#077). (Z)
- Targets `esp32`, `esp32s3` with `--radio`: `EN` low turns the simulated
  Wi-Fi off; before, the station stayed connected and an access point went on
  with its beacons (emu#072). (Z)
- `serve --target esp32s3` and `esp32`: an ELF file and a file that cannot be
  read have their own `EMU018` text (before: "not a valid flash image");
  `examples/README.md` names the file that starts (emu#062). (Z)
- Wi-Fi: the station joins a network on another channel than the own access
  point (before: always reason 2); the access point and its clients move to
  the new channel. A direct change between networks on two channels works too
  (emu#066). (Z)
- Wi-Fi NAT: a TCP connection whose firmware side is silent ends after 30 s
  instead of being repeated until the end of the run (emu#067). (Z)
- `serve --serial`: upload bytes given to the chip again after an early stop
  keep their baud rate (before: always 115200) (emu#060). (Z)
- Runtime memory report: a UART0 line longer than 512 bytes is no report
  (before: the cut line was read, with a wrong last number) (emu#061). (Z)
- `mem`: a link map region outside the chip's memory that ends where a known
  region ends gives `EMU011` (before: endless loop, memory grew until the
  process was killed); addresses and sizes beyond 64 bits in the map give
  `EMU044` (before: panic in debug builds) (emu#059). (Z)
- `mem`: an ESP32 ELF with an ESP32-S3 module gives `EMU011` (`firmware
  '<elf>' is not for esp32s3`), as the reverse; before: exit 0 and an S3
  table. Rule: a linker region outside the module chip's memory types
  refuses the ELF (emu#055, gap G7 of emu#045). (Y)
- simavr bridge: pending UART bytes and input levels wait in one queue per
  kind with one simavr timer each; up to 4096 of each reach the firmware
  (before: inputs beyond the 64 simavr timers were lost and the firmware's
  peripherals stalled) (emu#030). (Z)
- simavr bridge: reserved UART parity mode `UPM0 = 01` counts no parity bit
  in the frame length either, as the format `N` says (emu#031). (Z)
- Test `value_split_but_completed_in_time_is_accepted`: `T_REPLY` 800 ms so a
  runner that is not scheduled for 110 ms does not fail it; same checks
  (emu#037, TC-037-1). (Z)
- `scripts/fetch.sh`: a destination ending in `/` gives `FETCH003` as in
  `fetch.ps1` (emu#013). (Z)
- simavr bridge: the ELF device name is read only inside its section; no NUL
  gives `EMU011` (emu#014). (Z)
- Endpoint: a `sample` that follows output events in the same advance is
  sent after them; the run goes on after the `value` (emu#015). (Z)
- Session: `T_REPLY` also runs while a frame is partial; a reply completed
  after it gives `P0006` (DRAFT.md 3.3, emu#017). (Z)
- Endpoint: `Endpoint::new` returns a `Result` and rejects the capability
  `checkpoint` with `EMU029` until an adapter implements it (emu#016,
  decision 2026-12-11-016). (Z)
- Radio: `tune` applies from the node's horizon; a frame needs the channel
  for its whole time on the air. Results, trace order, losses and
  deliveries no longer depend on the call order between nodes; only `seq`
  follows the `send` call order (emu#032). (Z)
- Radio: a closed node hears no frame that starts after its close time and
  its queue no longer grows; `send`, `advance` and `tune` of a closed node
  give `EMU066` `radio node '<id>' is closed`; a second `close` returns an
  empty list (emu#033). (Z)
- Radio trace: positions are limited to +-1000000 m (`EMU064`, with the
  line in config text), so `rssi` is always a number; lines not written
  because of `EMU068` are kept and written at the next `advance` (same or
  new writer); docs say that a frame nobody hears gives no line (emu#034).
  (Z)
- Radio config reader: a leading UTF-8 BOM is skipped; numbers follow TOML
  (`.5`, `1.`, `01`, `1e_0`, `-_0` give `EMU064`; integers beyond i64 say
  so); a root key `radio = { ... }` or `radio.x` gives `EMU064`; every value
  error in config text names its line; docs say when `parse` gives `None`
  (emu#035). (Z)
- Radio: a microwave carrier that only touches the receiver band edge no
  longer counts, as for frames and routers (emu#036). (Z)
- simavr adapter: UART input bytes are spaced by the frame length of their
  format from the whole grammar (start, 5 to 9 data bits, parity for `E`
  and `O`, 1 or 2 stop bits), as `uart_bits_per_frame` of the bridge
  program; a format outside it is `EMU015`, never a guessed 11 bits
  (emu#041). (Z)
- simavr bridge: simavr 1.7 counts a parity bit in every UART frame; the
  bridge program now sets simavr's frame time to the real one (from
  `UCSR0C`) before each RX and TX byte, so back-to-back 8N1 input keeps
  pace (before: 474 of 1000 bytes at 115200 baud lost without an error).
  RXC comes 1 frame after the start bit (was 11 bit times for 8N1). A byte
  that does not fit into simavr's RX FIFO gives the warning `EMU033`
  (emu#042). (Z)
- ESP32-S3: GPIO32 to GPIO48 as plain outputs give `edge` messages;
  `GPIO_OUT1`, `GPIO_ENABLE1` (W1TS/W1TC) and `GPIO_IN1` are modelled and
  cleared by EN low; a write to the missing GPIO22 to GPIO25 no longer ends
  the session (QEMU patch 0007, example `gpio_bank1`, emu#038). (Z)
- ESP32-S3: UART0 and UART1 follow the GPIO matrix: `uart` messages carry
  the routed TX pins (default pins when not routed), `uart` input on a pin
  reaches the UART whose RXD takes from it, rerouting applies from the next
  byte, bytes on a pin no UART listens on give `EMU013` once per pin (hook
  `lohuwika_emu_uart_route`, QEMU patch 0008, example `uart_route`,
  emu#040). (Z)
- `esp32s3`: after `lohuwika-emu upload` the new firmware boots in the same
  run also when the old firmware ran from the flash before; the cache's
  flash mirror is refreshed so QEMU drops the old translated code (patch
  `0009`; before: panic loop, `EMU010`) (emu#039). (Z)
- ESP32: a write to the missing GPIO24, GPIO28 to GPIO31 (`GPIO_OUT`,
  `GPIO_ENABLE`, W1TS/W1TC) no longer ends the session; only real pins
  report (QEMU patch 0011, example `missing_pins`, emu#044). (Z)
- Chip matrix loader: large numbers give `EMU090` with the right reason and
  never panic. `entry_bytes * entries_per_page` beyond u32 gives the storage
  reason; ADC channels repeat only with equal unit and channel; a large ADC
  unit gives the unit reason; `--1` and `+-1` give the syntax reason
  (emu#084). (Z)
