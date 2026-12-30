# Power states (`power`)

emu#028: endpoints report power state changes of the emulated
microcontroller as the protocol message `power` (LoHuWiKa
`docs/protocol/DRAFT.md` 9.14). Only when the engine agreed the capability
`power` in `hello`; otherwise no `power` message is sent and a change does
not stop a run.

## Messages

`{"type":"power","t":<ps>,"domain":"cpu","state":<state>,"clock_hz":<hz>,"detail":<text>}`

- `t`: time of the instruction that changed the state, inside the horizon
  of the current `advance`. A change reported by the emulator after the
  horizon is held and sent in a later `advance` with its own `t` (R4).
- The first message of a run is the reset state at `t` 0.
- `clock_hz` only on running states (`active`, `run`): the CPU clock from
  then on. Missing when the clock is not modelled.
- `detail` only where a state has sub-modes.
- `esp32`, `esp32s3` with `--radio` also report `domain` `radio` (below).

## Per target

| Target | Emulator | States | `clock_hz` | Source |
|---|---|---|---|---|
| `atmega328p` | simavr | `active`, `idle`, `adc_noise_reduction`, `power_down`, `power_save`, `standby`, `extended_standby` (reserved SM values: `sleep_4`, `sleep_5`) | 16000000 on `active` | `SLEEP` with SMCR.SM |
| `stm32f4` | Renode | `run`, `sleep`, `stop`, `standby` | HCLK from RCC on `run`; missing for HSE | `WFI`, SCR.SLEEPDEEP, PWR_CR.PDDS |
| `stm32g0` | Renode | `run`, `sleep`, `stop` (`detail` `stop0`/`stop1`), `standby`, `shutdown` | HCLK from RCC on `run`; missing for HSE | `WFI`, SCR.SLEEPDEEP, PWR_CR1.LPMS |
| `esp32s3` | QEMU | `active`, `idle`, `light_sleep`, `deep_sleep` | CPU clock from SYSTEM_SYSCLK_CONF / CPU_PER_CONF on `active` | `WAITI` of core 0; RTC_CNTL `SLEEP_EN` (below) |
| `esp32` | QEMU | `active`, `idle` | missing (no clock model) | `WAITI` of core 0 |
| `scripted` | script | any | script | `power` statements |
| `rtl_verilator` | - | no `power` (no CPU) | - | - |

## Radio (`esp32`, `esp32s3`)

emu#064. Only with `--radio` ([wifi.md](wifi.md)), for the node of this
endpoint. No `clock_hz`, no `detail`.

| State | When |
|---|---|
| `off` | from reset to `esp_wifi_start`, after `esp_wifi_stop`, from `EN` low |
| `rx` | station or access point started, not sending |
| `tx` | from the start to the end of every frame sent, also beacons, probe requests and ACKs; air time at the rate of the frame |

- Frames without a gap are one `tx`. Frames of the station after
  `esp_wifi_stop` (deauthentication of clients) still give `tx`, then `off`.
- Bluetooth LE (emu#027, [ble.md](ble.md)): `rx` and `tx` only during
  advertising and connection events and in scan windows, else `off` if Wi-Fi
  is not started.
- No modem sleep: the simulated driver accepts `esp_wifi_set_ps` without
  effect, so the radio stays in `rx` between beacons. A chip with the
  ESP-IDF default (`WIFI_PS_MIN_MODEM`) switches its receiver off there and
  needs less current.

## Light and deep sleep (`esp32s3`)

emu#063. Real firmware: `esp_light_sleep_start`, `esp_deep_sleep_start`.

- `light_sleep` / `deep_sleep` at the write of `SLEEP_EN`. `active` when the
  CPU runs again: wake-up condition plus the wait for the clocks
  (`XTL_BUF_WAIT`, `CK8M_WAIT`, 4 cycles of the 136 kHz slow clock). ESP-IDF
  wakes up earlier by that time.
- After a light sleep the CPU runs 133 us later still: the switching time of
  the RTC main state machine. ESP-IDF v6.1.1 subtracts this time from every
  light sleep (`DEFAULT_HARDWARE_OUT_OVERHEAD_US` in `sleep_modes.c`), emu#091.
  A timer wake-up after 50 ms: esp_timer sees 50024 us from the second sleep
  on. In the first sleep ESP-IDF also subtracts 382 us for its own wake-up
  code (`DEFAULT_SLEEP_OUT_OVERHEAD_US`); QEMU runs that code in about 10 us,
  so the first sleep is 49664 us (0.67 % short). That rest is instruction
  timing (emu#056).
- The CPU clock after a light sleep is the clock before it (emu#094):
  ESP-IDF saves it from `SYSTEM_SYSCLK_CONF` and `SYSTEM_CPU_PER_CONF`,
  runs the sleep at the 40 MHz crystal and sets the saved clock again, with a
  new BBPLL calibration.
- Wake-up sources: timer, GPIO level (light sleep only), EXT1. No other source
  wakes the chip (EXT0, UART, touch, ULP, Wi-Fi, USB): it sleeps until the end
  of the run or `EN` low, without an error.
- A source that is active already at the start rejects the sleep, as on the
  chip (`ESP_ERR_SLEEP_REJECT`), no `power` message.
- Light sleep: cores, system timer and timer groups stand still. LEDC and bytes
  already on the way out of a UART go on (the chip stops them).
- Deep sleep: outputs are reported low, internal SRAM is lost, RTC memory and
  RTC time are kept. At the wake-up the chip boots again with reset cause 5.
  Pin hold (`gpio_hold_en`) is not modelled.
- With `--radio` the radio is `off` from the start of either sleep
  (emu#073, [wifi.md](wifi.md#model)); after a light sleep `rx` again at
  `active`.

## Limits

- Timing does not change with the state or the clock: the emulators keep
  their fixed instruction rate (simavr 16 MHz, Renode 16 MIPS, QEMU
  `-icount shift=2`). `clock_hz` reports what the firmware selected.
- simavr: the SE bit of SMCR is ignored (simavr sleeps at every `SLEEP`);
  peripherals keep running in every sleep mode.
- Renode: PWR is not modelled; PWR and RCC values come from the writes of
  the firmware. Renode calls the WFI hook at the next time quantum
  (100 us): the time of the WFI is computed from the executed instructions;
  inputs that wake the CPU in the rest of that quantum act at its end.
- QEMU, `esp32`: no light or deep sleep (RTC_CNTL): firmware calling
  `esp_light_sleep_start` or `esp_deep_sleep_start` hangs or does not sleep.
- QEMU: only core 0 (PRO CPU) is reported. The ESP32-S3 clock registers
  start at PLL 80 MHz, not at the crystal; after that they read the fields
  the firmware wrote (emu#094).
- Radio: Wi-Fi only, no Bluetooth LE (emu#027); transmit power is not
  reported.
