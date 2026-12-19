# 063 - Progress

Updated: 2026-12-19 20:30 UTC. Base: `origin/dev` at lock time.

## State

- Before: firmware `sleep` hangs at the first `esp_light_sleep_start`, last
  line `boot 1 cause=0`, no power message (QEMU without `0020`).
- `qemu/patches/0020-esp32s3-sleep.patch`, example `examples/esp32s3/sleep`,
  8 tests in `cli/tests/esp32/sleep.rs`: all pass. clippy ok.

## Next step

Full run, `SUMMARY.md`, merge. New ticket: Wi-Fi in a sleep (open problems).

## Decisions and assumptions

- 2026-12-19: patch number 0020: 0018 (emu#053) and 0019 (emu#052) are taken.
- 2026-12-19: no new hook file: `scripts/build-qemu.sh` (emu#018) unchanged.
  One new line in `scripts/build-examples-esp32.sh`, which 018 does not change.
- 2026-12-19: RC_SLOW in RTC_CNTL 136 kHz instead of 150 kHz: the calibration
  model already reports 136 kHz, a timer sleep would be about 10 % short.
- 2026-12-19: the CPU runs `XTL_BUF_WAIT + CK8M_WAIT + 4` slow clock cycles
  after the wake-up condition, from the register the firmware writes. ESP-IDF
  subtracts this time from the sleep.
- 2026-12-19: light sleep stops system timer and timer groups (XTAL and APB
  are off on the chip); ESP-IDF corrects `esp_timer` from the RTC time.

- 2026-12-19: example with `CONFIG_PM_SLP_IRAM_OPT=y`: without it ESP-IDF ends
  the first light sleep 8.6 ms early (`DEFAULT_SLEEP_OUT_OVERHEAD_US`), on the
  chip too. C1 checks the second sleep: ESP-IDF measures its wake-up time in
  the first.
- 2026-12-19: C2: `active` 309 us after the edge (clock wait), not at the edge.
- 2026-12-19: at a wake-up core 1 starts 1 us after core 0. Both at once: the
  vCPU loop decided the order, the run moved by 4 us with capability `power`.

## Errors found on the way

- GPIO wake-up came 9.45 ms late: a timer set while both cores stand lets the
  `-icount` clock jump. Reports come before the stop now, timers after the
  start of core 0.

## Tests

- 1 s light sleep: 5 ms wall time, 1 s idle: 34 ms.

## Open problems

- Wi-Fi world: a deep sleep does not turn the radio off yet (as 072 for `EN`).
