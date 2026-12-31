# qemu

Device hooks and patches for the Espressif QEMU fork (ESP32-S3, stage E2,
emu#006; ESP32, emu#021). QEMU itself is not in this repository and not a submodule:
`scripts/fetch-esp32.sh` downloads the pinned source release and
`scripts/build-qemu.sh` builds it with the files here into
`downloads/esp32/qemu/`.

- `hooks/`: new files copied into `hw/misc/` of the QEMU source.
  - `lohuwika_emu_core.c`/`.h`: bridge core, plain C, line protocol to
    `lohuwika-emu` (see the header). Also built by `bridge/tests/abi.rs` with a
    C test host.
  - `lohuwika_emu_qemu.c`: user-creatable object `lohuwika-emu` (`-object
    lohuwika-emu,id=lohuwika`): time, timer and stdio for the core; needs
    `-icount`.
  - `esp32s3_ledc.c`/`.h`: LEDC model (8 channels, 4 timers) that reports
    PWM through the GPIO matrix.
  - `lohuwika_esp32_ledc.c`/`.h`: ESP32 LEDC model (high and low speed, 8
    channels and 4 timers each), same way; replaces `misc.esp32.ledc` in
    the `esp32` machine (emu#021).
  - `lohuwika_esp32_uart.c`/`.h`: ESP32 UART subclass with the hooks (TX bit
    time from `UART_CLKDIV` and the APB or REF_TICK clock, RX) (emu#021).
  - `lohuwika_wifi.c`/`.h`: Wi-Fi mailbox device `lohuwika-wifi` for the
    `esp_wifi` shim (emu#025, [docs/wifi.md](../docs/wifi.md)); added to the
    `esp32` or `esp32s3` machine by `-object lohuwika-emu,id=lohuwika,wifi=on`.
    A second one for Bluetooth LE (emu#027, [docs/ble.md](../docs/ble.md)).
  - `lohuwika_emu_cpu.c`/`.h`: power state of core 0 (emu#028): `idle` at a
    halting WAITI, `active` with the CPU clock at the wake-up or a clock
    change; reported only after `power 1` from `lohuwika-emu`
    (`docs/power.md`).
- `patches/` (applied in order with `patch -p1`):
  - `0001`: hooks in GPIO (edges, output matrix), UART (TX bit time, RX,
    receiver off), unimplemented devices (`EMU017`), machine (LEDC), build
    files, QAPI object type.
  - `0002`: system timer keeps the tick fraction (no drift).
  - `0003`: RMT unimplemented device above the catch-all I/O region.
  - `0004`: fixed turns of the two cores under `-icount` (events do not
    depend on the `advance` step size).
  - `0005`: chip enable `EN` and strapping pins from the engine (emu#023):
    EN low stops the cores, clears the internal SRAM, reports driven pins
    low; EN high latches GPIO0, GPIO45, GPIO46 into `GPIO_STRAP` and resets
    the chip at once (GPIO0 low: ROM download mode). GPIO outputs, IO_MUX
    and system timer counters restart from their power-on state. Efuses
    `DIS_USB_SERIAL_JTAG_DOWNLOAD_MODE`, `DIS_USB_OTG_DOWNLOAD_MODE` set:
    download over UART0 only.
  - `0006`: `esp32` machine (emu#021): ESP32 GPIO offsets, pins 32 to 39
    (`GPIO_OUT1`, `GPIO_ENABLE1`, `GPIO_IN1`), IO_MUX registers mapped by
    pin, the two hooks above, APB clock to the UART; startup-only blocks
    (analog, RTC IO, SENS, SDIO, APB control, I2S) without `EMU017` (RMT
    and PCNT keep it); a core reset by the other core is reset alone at
    once (no machine reset from the main loop, which made runs differ);
    eFuse operations take 100 us instead of 100 ms (the ROM polls them,
    minutes under `-icount`).
  - `0007`: ESP32-S3 GPIO32 to GPIO48 as plain outputs (emu#038): offsets
    of `GPIO_OUT1`, `GPIO_ENABLE1` (with W1TS/W1TC) and `GPIO_IN1` for the
    bank 1 code of `0006`; a pin mask keeps the missing GPIO22 to GPIO25
    unreported.
  - `0008`: UART pins of the ESP32-S3 GPIO matrix (emu#040): the GPIO model
    keeps `GPIO_FUNCn_IN_SEL_CFG` and reports the TX and RX pins of UART0
    and UART1 to the bridge (`lohuwika_emu_uart_route`) at reset and after
    each change; the core then names the pins in its `uart` lines and
    takes RX bytes by pin (`rx` line).
  - `0009`: ESP32-S3 flash cache (emu#039): a page mapped into the cache's
    flash mirror is written with `address_space_write`, so QEMU drops code
    it translated from the page's old content. Without it the firmware
    booted after an `upload` ran the old firmware's code in the same run
    (panic loop, `EMU010`).
  - `0010`: power states (emu#028): WAITI and the end of its halt call
    `lohuwika_emu_cpu.c`; the ESP32-S3 clock model takes the CPU clock from
    writes to `SYSTEM_SYSCLK_CONF` and `SYSTEM_CPU_PER_CONF` (reads keep
    the reset values).
  - `0011`: the pin mask of `0007` for the ESP32 (emu#044): the missing
    GPIO24, GPIO28 to GPIO31 are never reported.
  - `0012`: flash wear (emu#050): the SPI flash model `m25p80` reports
    every erase to the bridge (`lohuwika_emu_flash_erase`).
  - `0013`: builds `lohuwika_wifi.c`; QAPI property `wifi` of `lohuwika-emu`
    (emu#025). Number 0010 belongs to emu#028, 0012 to emu#050.
  - `0014`: every GPIO is an input (emu#046): the engine's level (`input`
    line) reaches `GPIO_IN`/`GPIO_IN1` of pins without output enable; GPIO
    interrupts (`GPIO_PINn` type and enable, `GPIO_STATUS`/`STATUS1` with
    W1TS/W1TC, CPU interrupt registers, source `ETS_GPIO_INTR_SOURCE`); the
    `esp32` machine gets an input handler for the GPIO levels. Not
    modelled: NMI, SDIO and wake-up bits, `FUN_IE`, pull-down. Numbers
    0010 and 0013 belong to emu#028 and emu#025.
  - `0015`: chip enable `EN` and strapping pins of the ESP32 (emu#048), as
    `0005`: EN low stops the cores, clears the internal RAM, reports driven
    pins low; EN high latches GPIO0, 2, 4, 5, 12, 15 into `GPIO_STRAP`,
    sets the RTC controller to its power-on state and resets the chip at
    once. GPIO12 high: `EMU050`. Default `GPIO_STRAP` 0x13 (QEMU: 0x12).
    The SDIO slave DMA (SLC) reports its links parked: the ROM waits for
    that in download mode.
  - `0016`: a flash erase takes time (emu#051): `m25p80` is busy (status bit
    0) for 45 ms (4 KiB), 120 ms (32 KiB), 150 ms per 64 KiB; other commands
    than status read and reset are ignored meanwhile.
  - `0017`: a guest reset ends QEMU (`-no-reboot`) only after the UART bytes
    that wait for the line are out (emu#054, `lohuwika_emu_core_reset`).
  - `0018`: CCOUNT and CCOMPARE of the ESP32-S3 count at the CPU clock the
    firmware selects (emu#053), not at 40 MHz.
  - `0019`: the UART TX FIFO empties at the line rate (emu#052):
    `TXFIFO_CNT`, the transmitter state (`ST_UTX_OUT`) and the interrupts
    `TXFIFO_EMPTY` and `TX_DONE` follow the bytes that wait in the bridge.
  - `0020`: light and deep sleep of the ESP32-S3 (emu#063): RTC_CNTL sleep
    registers, main timer alarm, wake-up by timer, GPIO level and EXT1.
    RC_SLOW in RTC_CNTL 136 kHz as the calibration reports it (QEMU:
    150 kHz). EN low and high also reset RTC_CNTL.
  - `0021`: SAR ADC of both chips, one-shot conversions (emu#047): new
    model `hw/misc/lohuwika_esp32_sens.c`, the voltage comes from the engine
    (`sample`, `value`). See [docs/adc.md](../docs/adc.md). Numbers 0018 to
    0020 belong to emu#053, emu#052 and emu#063.
  - `0024`: internal pull-up of the pads (emu#086): an input pad that the
    engine has not driven reads 1 with its pull-up on. ESP32-S3: IO_MUX
    (register 0 `PIN_CTRL`, register n + 1 GPIOn) is mapped to the GPIO
    model, all 49 pads. ESP32: the RTC pads (GPIO0, 2, 4, 12 to 15, 25 to
    27, 32 to 39) take the pull-up from the `RUE` bits of RTC IO (ESP-IDF
    `rtc_gpio_pullup_en`), not from IO_MUX; the RTC IO registers keep what
    the firmware writes and reset with the GPIO model. GPIO34 to GPIO39
    have no pull resistor. Pull-down or no pull reads 0. Pull-up and
    pull-down both on read 1 (the chip's level is undefined; assumed).
    Number 0023 belongs to emu#091.
  - `0025`: an open-drain output 1 releases the line (emu#087): a pad with
    `GPIO_PINn_PAD_DRIVER` that outputs `GPIO_OUT` 1 reads in `GPIO_IN`,
    `GPIO_IN1`, interrupts and wake-up the level outside (the engine's
    level, else the pull-up): wired AND. Output 0 drives 0; push-pull pads
    read their own output. Peripheral signals through the GPIO matrix are
    not covered. The endpoint still reports level 1 for a released pad:
    the protocol has no released level. Numbers 0023 and 0024 belong to
    emu#091 and emu#086; one line of context, so it applies with and
    without 0024.
  - `0027`: I2C master signals on the GPIO matrix pins (emu#088), both
    chips. The ESP32 I2C model (`hw/i2c/esp32_i2c.c`) plays each
    transaction as steps of SCL and SDA (start, 8 bits and the acknowledge
    clock per byte, stop) at the times of its timing registers (ESP32: APB
    80 MHz; ESP32-S3: `I2C_SCLK` and its divider); interrupts, RX bytes,
    done bits and `BUS_BUSY` follow the wire. The pins of
    `I2CEXTn_SCL_OUT` and `I2CEXTn_SDA_OUT` report the master's own drive
    (released: 1). A NACK where an ACK is expected ends with a stop. The
    ESP32-S3 machine gets two instances with its registers (opcodes, 8
    commands, FSM reset, bus clear) and no device on the bus; the ESP32 bus
    keeps its `tmp105` at 0x48. Devices on the host side cannot answer
    (no ACK, no data from the pins). Numbers 0023 to 0026 belong to
    emu#091, emu#086, emu#087 and emu#094 (its branch). emu#097: after an
    address NACK with ack check off, the rest of the `WRITE` goes out as
    data bytes that no device takes (before: the next byte started a new
    transfer as an address); a command that adds no line change (after
    `END`) keeps the levels of SCL and SDA; the ESP32 stop hold time has
    14 bits (the other ESP32 fields 10 bits, the ESP32-S3 fields 9 bits).
  - `0028`: GPSPI2 master of both chips (emu#089), new model
    `hw/misc/lohuwika_esp32_gpspi.c` above the machine's SPI2 region
    (ESP32 HSPI, ESP32-S3 FSPI). A user transaction (`SPI_CMD.USR`) plays
    SCLK, MOSI and CS0 to CS2 (ESP32-S3: CS5) as GPIO matrix signals at
    the rate of `SPI_CLOCK` (80 MHz APB; ESP32-S3 also XTAL 40 MHz) and
    samples MISO from the pad of SPIQ (matrix pin, constant, or the IO_MUX
    pin); then the done bit (ESP32 `SPI_SLAVE.TRANS_DONE`, ESP32-S3
    `SPI_DMA_INT_RAW.TRANS_DONE`) and its interrupt. Phases command,
    address, dummy, data out, data in; full duplex; bit order; W0 to W15
    (W8 with the high part bits). Not modelled: slave mode, DMA, dual,
    quad and octal lines, the direct IO_MUX outputs, CS setup and hold
    times, MISO delay. ESP32: `GPIO_FUNCn_IN_SEL_CFG` is kept (offset
    0x130). GPIO model: a pad that the matrix gives the signal of a
    peripheral without a model, with the peripheral's output enable
    (`OEN_SEL` 0), is not driven; the boot leaves the SPI0 flash signals
    on ESP32 GPIO7 to GPIO11 with `GPIO_ENABLE` set, which drove those pads
    low. Numbers 0025 to 0027 belong to emu#087, emu#094 and emu#088.
    8 and 16 bit reads and writes take their bytes of the register; a
    write keeps the other bytes (emu#098).
  - `0029`: UART pins of the ESP32 GPIO matrix (emu#090), as `0008`: the
    ESP32 GPIO model reports the TX and RX pins of UART0, UART1 and UART2
    (signals 14, 17, 198; IO_MUX pins GPIO1/GPIO3, GPIO10/GPIO9,
    GPIO17/GPIO16) to the bridge, from `GPIO_FUNCn_OUT_SEL_CFG` and
    `GPIO_FUNCn_IN_SEL_CFG` (kept since `0028`). Numbers 0026 to 0028
    belong to emu#094, emu#088 and emu#089.
  - `0030`: DAC of the ESP32, touch sensor of both chips (emu#074), see
    [docs/dac-touch.md](../docs/dac-touch.md). DAC: `RTC_IO_PAD_DAC1` and
    `RTC_IO_PAD_DAC2` in the GPIO model. Touch: the SENS model and the touch
    registers of RTC_CNTL.
- ESP32 ROM images: not in the QEMU build; `scripts/fetch-esp32-rom.sh`
  (pinned SHA-256) into `downloads/esp32/rom/`, never committed or shipped.
  The package finds them at start (emu#043, `docs/PACKAGE.md`).
- The hook ABI for device models: `bridge/include/lohuwika_emu.h`
  (`LOHUWIKA_EMU_ABI` 1).

All files here: GPL-2.0-or-later, no code from `simavr/`.
