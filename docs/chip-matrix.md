# Chip matrix files (emu#078)

One file per chip says what the real chip can do: every GPIO with every
function, memory sizes, the kind of non-volatile storage, and the modules.
Tests of emu#079 (run every pin function) and emu#080 (memory limits, NVS,
[esp32-memory-matrix.md](esp32-memory-matrix.md)) are generated from it. Rule for new chips: [TESTING.md](TESTING.md#new-chips).

| Chip | File | GPIOs |
|---|---|---|
| `esp32` | `bridge/data/matrix/esp32.toml` | 34 |
| `esp32s3` | `bridge/data/matrix/esp32s3.toml` | 45 |

The files describe the chip, not the emulator. Where the target differs,
`target_agrees_with_the_matrix` in `bridge/src/qemu_reference.rs` fails, or
the difference is a gap test with its own ticket (rule of emu#045 R5).

## Loader

`lohuwika_emu_bridge::matrix`: `builtin(chip)` (files built into the
program), `load(path)`, `parse(file, text)`. Result: a `Matrix` with
`gpios`, `memory`, `storage`, `adc`, `ledc`, `uarts`, `modules`, and the
helpers `gpio(n)`, `pins_with(function)`, `cells()` (every GPIO and function
pair), `module(name)`.

Bad file: error `EMU090`, text `matrix <file>: <field>: <reason>`, with
` (line <n>)` when the place is known. `<file>` is the file name. Examples:

```text
matrix esp32.toml: source: missing (line 320)
matrix esp32.toml: function: unknown pwmm (line 322)
matrix esp32.toml: gpio_count: 35 given, 34 [[gpio]] entries (line 13)
matrix esp32.toml: syntax: unexpected text after the value (line 10)
```

## Syntax

A strict TOML subset, so every accepted file is valid TOML for other tools:
comments, bare keys (`A-Z a-z 0-9 _ -`), `[table]`, `[a.b]`, `[[array]]`,
strings in `"..."` with only the escapes `\"` and `\\`, decimal integers,
`true`, `false`, and arrays of these (also over several lines). No floats,
no inline tables, no quoted keys, no dates. Unknown keys are errors.

## Sources

Every entry has `source = "<id> <where>"`; several references are separated
by `; `. `<id>` names a `[sources.<id>]` table, `<where>` the section, table
or symbol. A source is either a datasheet or an ESP-IDF file:

```toml
[sources.ds]
title = "ESP32 Series Datasheet"
version = "v5.3"

[sources.caps]
file = "components/soc/esp32/include/soc/soc_caps.h"
tag = "ESP-IDF v6.1.1"
```

Each function has a `[function.<name>]` table with the source of its pin
rule. Each `[[gpio]]` cites the pin list it comes from. The data is an own
table of numbers and names; no datasheet text is copied.

## Top level

| Key | Meaning |
|---|---|
| `schema` | Format version, `1` |
| `chip` | Target id, for example `esp32` |
| `name` | Chip name in messages |
| `gpio_count` | Number of GPIO pads; must equal the `[[gpio]]` entries |
| `source` | Where the pin count comes from |

## `[[gpio]]`

One entry per GPIO pad. A pad the chip lacks (ESP32 GPIO20, GPIO24) has no
entry; the endpoint refuses it with `P0002`.

| Key | Meaning |
|---|---|
| `gpio` | GPIO number |
| `functions` | Function names, see below |
| `adc` | `[unit, channel]`, present exactly with `adc` |
| `touch` | Touch channel of the datasheet, present exactly with `touch` |
| `dac` | DAC output of the datasheet (`DAC_1` = 1), present exactly with `dac` |
| `source` | Pin list of the datasheet |

Functions. UART, I2C, SPI and PWM go through the GPIO matrix (any pin with
the needed direction) or the IO_MUX.

| Name | Meaning |
|---|---|
| `input` | Digital input; every pad |
| `output` | Push-pull output driver |
| `input-only` | No output driver (ESP32 GPIO34 to GPIO39) |
| `pull-up` | Internal pull-up resistor |
| `pull-down` | Internal pull-down resistor |
| `open-drain` | Output as open drain |
| `pwm` | LED PWM controller (LEDC) output |
| `uart-tx` | UART TX (and RTS) |
| `uart-rx` | UART RX (and CTS) |
| `i2c` | I2C SCL or SDA (open drain, both directions) |
| `spi-out` | SPI master SCLK, MOSI, CS |
| `spi-in` | SPI master MISO |
| `adc` | ADC channel |
| `dac` | DAC output |
| `touch` | Capacitive touch channel |
| `strapping` | Latched at reset (boot mode, flash voltage, log) |
| `spi-mem` | SPI0/1 bus to flash and PSRAM |
| `psram` | Extra quad PSRAM pin outside the SPI0/1 bus (ESP32 GPIO16, GPIO17) |
| `octal-psram` | Upper data lines and DQS of octal PSRAM (ESP32-S3 GPIO33 to GPIO37) |

`input-only`, `strapping`, `spi-mem`, `psram` and `octal-psram` are
attributes (`Function::is_attribute`): facts about the pad, not something
firmware runs. emu#079 counts them as cells that are not run.

Checks: every pad has `input`; it has `output` or `input-only`; an
`input-only` pad has no `output`, pull, `open-drain`, `pwm`, `uart-tx`,
`i2c`, `spi-out` or `dac`; channels are unique per kind; every used function
has its `[function.<name>]` table.

## Chip tables

| Table | Keys |
|---|---|
| `[memory]` | `sram_kib`, `rom_kib`, `rtc_fast_kib`, `rtc_slow_kib`, `efuse_bits`, `psram_map_mib` (external RAM the CPU maps at a time: ESP32 4, ESP32-S3 32), `source` |
| `[storage]` | `kind` (only `nvs-flash`), `sector_bytes` (flash sector = NVS page), `entry_bytes`, `entries_per_page`, `default_partition_bytes` (`nvs` row of the ESP-IDF default partition table), `eeprom` (`false`: neither chip has EEPROM), `source` |
| `[adc]` | `units`, `min_bits`, `max_bits`, `source` |
| `[[adc.atten]]` | `atten` (0 to 3), `min_mv`, `max_mv` (effective range of the datasheet calibration table), `source` |
| `[ledc]` | `channels`, `timers`, `max_duty_bits`, `source` |
| `[[uart]]` | `uart`, `tx`, `rx` (default IO_MUX pins), `source` |

## `[[module]]`

One entry per module of `bridge/data/esp32-modules.txt`, same sizes. Internal
memory comes from `[memory]`.

| Key | Meaning |
|---|---|
| `name` | Module name of `serve --module` |
| `flash_mib`, `psram_mib` | Sizes |
| `psram_mode` | `none`, `quad` or `octal` |
| `flash_pins` | GPIOs the module flash uses |
| `psram_pins` | GPIOs the PSRAM uses in addition |
| `not_led_out` | Other pads without a module pin |
| `source` | Module datasheet |

A GPIO is in at most one of the three lists. `serve --module` refuses
`flash_pins` and `psram_pins` (emu#049) and `not_led_out` (emu#085). The
target keeps its own copy (`Module::reserved`, `Module::has_no_pin`);
`target_agrees_with_the_matrix` compares it with the file.

## Add a chip

1. Write `bridge/data/matrix/<chip>.toml` from the datasheet and ESP-IDF
   `soc` headers. Name the source of every entry.
2. Add it to `matrix::CHIPS` and `matrix::builtin_text`.
3. Compare the target with it, like `target_agrees_with_the_matrix`.
4. Run the emu#079 and emu#080 tests for the chip. Supported only when green.
