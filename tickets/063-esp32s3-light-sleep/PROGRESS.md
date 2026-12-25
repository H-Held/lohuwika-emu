# 063 - Progress

Updated: 2026-12-19 20:30 UTC. Base: `origin/dev` at lock time.

## State

- Code, example, docs and 8 tests done. Before: firmware `sleep` hangs at the
  first `esp_light_sleep_start` (QEMU without `0020`).
- Full run on 79a9135: 591 passed, 1 failed, 8 ignored. Failed:
  `power_states_of_waiti_and_clock`, two golden times (expected, below).
  fmt, clippy, deny ok. Patch on fresh QEMU source = built source.
- Waits for Henry: `decisions/open/2026-12-19-063-power-trace-golden.md` (`dev`).

## Next step

After answer A: in `cli/tests/traces/esp32s3_power.power` `22825420000` to
`23753392000` and `39026564000` to `39954560000`, own commit with
`Test-Change: TC-063-1` in all five places. If 053 or 052 merged before:
merge `dev`, build QEMU, measure the times again. Full run, `SUMMARY.md`, merge.

## Test changes

- TC-063-1 (2026-12-25): messages 4 and 5 of the golden power trace, per
  Henry's answer A (2026-12-21). Measured after the merges of 053 and 052:
  `41858252000`, `49984280000` (+0.94 ms each). See `docs/TEST_CHANGES.md`.
- TC-063-2 (2026-12-25): after 053 the first light sleep is 49495 us (1.01 %
  short). ESP-IDF subtracts the wake-up time of a real chip there. The check
  moved unchanged into the ignored `gap_first_light_sleep_lasts_the_set_time`,
  ticket 091. The second sleep keeps its 1 % check.

## Golden times: cause

- QEMU counted the slow clock with 150 kHz, the calibration reported 136 kHz.
  The boot waits 10 ms in slow clock cycles: it got 9.07 ms, now 9.999 ms.
- Proof: 063 with the old mismatch passes the old trace. With both at 150 kHz
  the time is 23755796000, also 0.93 ms later: every consistent clock moves it.
- 136 kHz kept: datasheet.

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

- Patch `0020` does not apply after `0018` (053): one hunk in
  `hw/xtensa/esp32s3.c` (end of `Esp32s3SocState`). Whoever of 053 and 063 merges
  second makes its patch again. `0021` (047) applies in every order.

- Wi-Fi world: a deep sleep does not turn the radio off yet (as 072 for `EN`).
