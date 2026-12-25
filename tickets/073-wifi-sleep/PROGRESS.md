# 073 - Progress

Updated: 2026-12-25 02:20 UTC

## State

Started. Design below, no code yet.

## Next step

Core line `sleep <t> <state>`, bridge `World::light_sleep`/`wake`, deep
sleep as `World::power_off`, example `wifi_sleep`, tests.

## Decisions and assumptions

- 2026-12-25: QEMU reports every sleep change as its own line
  `sleep <t> <state>` (core function `lohuwika_emu_sleep`, ABI 1 without a
  new number), always, not only after `power 1`. Reason: R3; `power 1`
  always on would stop the run at every WAITI.
- 2026-12-25: deep sleep = `World::power_off` (072). Light sleep: the
  radio sends and hears nothing (Wi-Fi and Bluetooth LE); frames queued
  before the sleep wait, frames made during it are dropped; timers of the
  world go on. Source: ESP-IDF v6.1.1 `docs/en/api-reference/system/sleep_modes.rst`:
  "In Deep-sleep and Light-sleep modes, the wireless peripherals are
  powered down. ... Wi-Fi and Bluetooth connections are not maintained in
  Deep-sleep or Light-sleep mode, even if these functions are not called."
  So a sleep over the beacon timeout (6 s) ends the link with reason 200,
  seen by the firmware after the wake-up.

## Rejected approaches

- `power 1` to QEMU always with Wi-Fi and dropping CPU states in the
  bridge: every WAITI would stop the run.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None.
