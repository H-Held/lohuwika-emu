# 107 - ESP32: RTC IO settings survive a core reset

- Status: in-progress
- Difficulty: medium (QEMU GPIO model, reset levels, new test firmware command)
- Task: none
- Requested by: emu#106 (cleanup, finding P1)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/107-esp32-rtc-io-core-reset
- Merge into: dev
- Needs: none
- Related: 074, 086
- Decision: none
- Version impact: Z

## Goal

A core reset resets the digital core without the RTC part
(ESP-IDF v6.1.1, `components/soc/<chip>/include/soc/reset_reasons.h`: "Core
Reset: Reset the whole digital system except RTC sub-system"). The RTC IO
registers are in the RTC part: DAC output (ESP32, emu#074) and pulls of the RTC
pads (emu#086). The GPIO model clears them at every reset of the
peripherals. After a watchdog core reset the DAC goes off and the pulls are
gone; the chip keeps both until the firmware changes them.

## Requirements

- R1: After a core reset (software `RTC_CNTL_SW_SYS_RST`, timer watchdog) the DAC
  keeps its voltage: no `analog` message for the reset.
- R2: The RTC pulls of a pad stay after a core reset.
- R3: A system or chip reset (power-on, `EN` low, RTC watchdog system reset)
  switches the DAC off and clears the pulls, as before.

## Edge cases and errors

- A software reset of the CPU (`esp_restart` on `esp32`) resets no peripheral:
  unchanged.
- First show the fault with a test. If it cannot be shown, record that and
  close the ticket without a change.

## Affected areas

- `qemu/patches/`: new patch, `hw/gpio/esp32_gpio.c`, machine reset.
- `examples/components/lohuwika_matrix/`: command for the reset.
- `cli/tests/esp32/`, `docs/dac-touch.md`.

## Out of scope

- ESP32-S3: its pulls come from IO_MUX (patch `0024`), which a core reset clears
  on the chip too; it has no DAC.
- Pad hold, deep sleep of the ESP32, other RTC registers.
- Touch sensor registers: the firmware sets them up again after a reset.

## Decisions and assumptions

- 2026-12-31: found by reading `esp32_soc_reset`
  (`ESP32_SOC_RESET_PERIPH` resets the GPIO model) and patch `0030`; not run.
- 2026-12-31: only `esp32`; the first text also named the ESP32-S3 (wrong: see out of scope).
