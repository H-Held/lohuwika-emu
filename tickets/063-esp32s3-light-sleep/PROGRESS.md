# 063 - Progress

Updated: 2026-12-19 19:15 UTC. Base: `origin/dev` at lock time.

## State

- Before: firmware `sleep` hangs at the first `esp_light_sleep_start`, last
  line `boot 1 cause=0`, no power message (QEMU without `0020`).
- `qemu/patches/0020-esp32s3-sleep.patch` written: RTC_CNTL sleep registers,
  main timer alarm, wake-up by timer, GPIO, EXT1; light and deep sleep in the
  ESP32-S3 machine. Not tested yet.
- Example firmware `examples/esp32s3/sleep` builds.

## Next step

Build QEMU, run the firmware, write `cli/tests/esp32/sleep.rs` (C1 to C5,
sleep without source, `EN` during a sleep), docs, full run.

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

## Open problems

- Wi-Fi world: a deep sleep does not turn the radio off yet (as 072 for `EN`).
