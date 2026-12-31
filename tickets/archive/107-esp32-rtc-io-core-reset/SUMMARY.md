# 107 - Summary

- Result: closed without a change. The fault cannot be shown: a core reset by the firmware never reaches the RTC IO registers.
- Merged into: nothing merged, only this ticket on dev. Version impact: none.

## What was tried

QEMU of `dev` `5113c24`, with a test command in the matrix firmware that calls `esp_rom_software_reset_system` (core reset):

- DAC on GPIO25 at code 128, then the core reset: the session ends with `EMU010: ... exited with code 0 during the run`. No `analog`
  message comes before that.
- Pull-up of GPIO27, then the core reset: the same end.

Reason: QEMU runs with `-no-reboot`. Every reset by the firmware (panic, watchdog, `esp_restart`, core reset) ends the run on purpose
(emu#039 R2, emu#054, `cli/README.md`). Only `EN` starts the chip again in one run. That is a chip reset: DAC off and pulls cleared are
right there (`a_reset_by_en_switches_the_dac_off`).

The finding P1 of [cleanup 106](../../../docs/reviews/2026-12-31-106-cleanup.md) came from reading `esp32_soc_reset` only.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-31 | no change, test command and tests not merged | the ticket asks to close it when the fault cannot be shown |

## Tests

No code changed. C3 is covered by `a_reset_by_en_switches_the_dac_off`. C1, C2 and C4 cannot run.

## Test changes

None.

## Open points

- If a reset inside a run is supported one day, `esp32_gpio_reset_hold` has to keep the RTC IO registers at a core reset.
