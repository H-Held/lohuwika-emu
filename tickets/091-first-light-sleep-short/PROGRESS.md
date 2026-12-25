# 091 - Progress

Updated: 2026-12-25 04:25 UTC

## State

Fix done on the branch: QEMU patch `0023-esp32s3-light-sleep-wake-time.patch`
(CPU runs 133 us later after a light sleep). Gap test runs without
`#[ignore]`. All `sleep::` tests pass with the new QEMU.

## Next step

Merge `dev`, full test run under the full-run lock, merge.

## Decisions and assumptions

- 2026-12-25: ESP-IDF v6.1.1 uses 382 us (`DEFAULT_SLEEP_OUT_OVERHEAD_US`)
  and 133 us (`DEFAULT_HARDWARE_OUT_OVERHEAD_US`) for the ESP32-S3, not 318
  and 56 (those are the ESP32-C6 and C5 values named in `rd.md`).
- 2026-12-25: measured with a probe firmware that prints ESP-IDF's
  `s_config` (dev QEMU): first sleep adjustment 823 us = 133 + 382 + 309
  (clock wait), measured wake-up code (`sleep_time_overhead_out`) 17 us; second
  adjustment 458 us. So the emulator lacked the 133 us in every sleep (second
  sleep 49863 us) and runs ESP-IDF's wake-up code in about 10 us instead of
  382 us (first sleep 49495 us).
- 2026-12-25: the 133 us are modelled as hardware time between the clock wait
  and the CPU start of a light sleep (ESP-IDF: "hardware state switching time
  of the rtc main state machine"). Deep sleep unchanged (out of scope). The
  382 us rest is instruction timing (emu#056); first sleep now 49628 us
  (0.74 % short), second 49995 us.
- 2026-12-25: TC-091-1: the GPIO wake-up test expects 433 to 453 us after the
  edge (was 300 to 320 us), same width.

## Ideas

- After a light sleep the firmware runs at 80 MHz, not at the 160 MHz it had:
  ESP-IDF saves the clock by reading SYSTEM_CPU_PER_CONF, which keeps its
  reset value in QEMU (documented limit in `docs/power.md`). New ticket.

## Rejected approaches

- BBPLL calibration time (BBPLL_CAL_DONE late): ESP-IDF takes the fast path
  after the wake-up (PLL not calibrated again), so the sleep did not change;
  it only moved the time before the first sleep.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- sleep::` (own QEMU) | 9 passed; 0 failed; 0 ignored |
| same, dev QEMU (without `0023`) | 7 passed; 2 failed (gap test 49495 us, GPIO wake 309 us) |
| C4: gap test with a 100 ms copy of the example | fails: 99625 us |
| fmt, clippy, deny, hygiene | ok |

## Test changes

- TC-091-1: GPIO wake-up window 433 to 453 us.
- TC-063-2: skip removed ("Skip removed by" filled).

## Open problems

None.
