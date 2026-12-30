# 094 - ESP32-S3: after a light sleep the CPU runs at 80 MHz instead of its clock

- Status: in-progress
- Difficulty: medium (clock register model of QEMU; may move golden times)
- Task: none
- Requested by: emu#091 (found while measuring, 2026-12-25)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/094-esp32s3-clock-after-light-sleep
- Merge into: dev
- Needs: none
- Related: 091, 063, 053, 028
- Decision: [094](../../decisions/closed/2026-12-25-094-boot-times-and-wifi-line-order.md)
- Version impact: Z

## Goal

`examples/esp32s3/sleep` runs at 160 MHz (ESP-IDF default) before its first
light sleep. After the wake-up, the `power` message says 80 MHz, and the
firmware really runs at 80 MHz (CCOUNT, `esp_clk_cpu_freq()`). Cause: before
the sleep ESP-IDF saves the clock with `rtc_clk_cpu_freq_get_config()`, which
reads `SYSTEM_CPU_PER_CONF` and `SYSTEM_SYSCLK_CONF`. In QEMU these registers
keep reading their reset values (`CPUPERIOD_SEL` 0: 80 MHz), see
`docs/power.md`, "Limits", and patches `0010`, `0018`. ESP-IDF then restores
80 MHz. A real chip restores 160 MHz.

## Requirements

- R1: After a light sleep, the CPU runs at the clock it had before the sleep:
  the `power` message after the clock restore and CCOUNT show 160 MHz for
  `examples/esp32s3/sleep`.
- R2: The clock registers read the values the firmware wrote (or the clock
  model gives ESP-IDF the selected clock in another way that a real chip also
  gives).

## Edge cases and errors

- Firmware with `CONFIG_ESP_DEFAULT_CPU_FREQ_MHZ_80`: 80 MHz after the sleep
  too (no fixed 160 MHz).
- Golden times (`cli/tests/traces/esp32s3_power.power`) may move when the
  reads change. Then Henry decides (`decisions/open/`), as in emu#053.

## Affected areas

- `qemu/patches/` (new patch for `hw/xtensa/esp32s3_clk.c`), `docs/power.md`,
  `cli/tests/esp32/sleep.rs` or a new test.

## Out of scope

- ESP32 (classic), deep sleep, instruction timing (emu#056).

## Decisions and assumptions

- 2026-12-25: found in emu#091 with a probe firmware; `esp_rom_delay_us(1000)`
  after the sleep takes 1000 us, so CCOUNT and ESP-IDF agree on 80 MHz.
- 2026-12-30: decision A (Henry).
