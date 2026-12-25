# 094 - Progress

Updated: 2026-12-25 10:05 UTC

## State

Blocked on Henry's decision
`decisions/open/2026-12-25-094-boot-times-and-wifi-line-order.md`.
The fix works: QEMU patch `qemu/patches/0026-esp32s3-clock-read-back.patch`
and test `sleep::speed_medium::light_sleep_keeps_the_cpu_clock` are on this
branch. Two existing tests fail with the fix; both need the decision (below).
`dev` (with 0024) is merged into this branch.

## Next step

After answer A:

1. `cli/tests/traces/esp32s3_power.power`: messages 2 to 5 get the times of
   "Golden times" below, with comment `Test-Change TC-094-1` and the
   decision file. Record TC-094-1 in the five places.
2. `cli/tests/esp32/wifi.rs`, `SLEEP_RUN`: accept "woke 4" and
   "wifi: disconnected 200" after the 7 s sleep in either order (they come
   from two tasks), every other line unchanged and in order. Record it as
   TC-094-2 in the five places.
3. Full run, SUMMARY, archive, merge into `dev`. The coordinator then swaps
   the shared QEMU (patch 0026).

After answer B: close the ticket as `failed`, the firmware keeps 80 MHz
after a light sleep.

## Decisions and assumptions

- 2026-12-25: fix R2 by read-back of the writable fields, as on the chip:
  `PRE_DIV_CNT`, `SOC_CLK_SEL` of `SYSTEM_SYSCLK_CONF`; `CPUPERIOD_SEL`,
  `PLL_FREQ_SEL`, `CPU_WAIT_MODE_FORCE_ON`, `CPU_WAITI_DELAY_NUM` of
  `SYSTEM_CPU_PER_CONF`. `CLK_XTAL_FREQ` and `CLK_DIV_EN` stay read-only.
  The shadow copies and the "differs from its reset value" rule of 0010 are
  gone: the registers are the state.
- 2026-12-25: the reset values stay (PLL 80 MHz, CCOUNT 40 MHz, 0018). The
  power message at time 0 stays 80 MHz (emu#053 decision).
- 2026-12-25: patch number 0026: 0024 is 086 (merged), 0025 is 087 (open).
  0026 touches only `hw/xtensa/esp32s3_clk.c`.
- 2026-12-25: C3, C4 were run with a temporary probe firmware (copy of
  `examples/esp32s3/sleep` that prints `esp_clk_cpu_freq()` and the CCOUNT
  rate over 1000 us of esp_timer after each sleep), not committed. The
  example itself is unchanged, so no shared firmware must be built again.

## Why tests move

Before, ESP-IDF read `SOC_CLK_SEL` = PLL also when it ran at the crystal.
So `rtc_clk_cpu_freq_set_config()` skipped `rtc_clk_bbpll_enable()` and
`rtc_clk_bbpll_configure()` (calibration wait and `esp_rom_delay_us(10)`)
when it left the crystal. Now it runs them, as on the chip: once in the
bootloader, once at the app start, once after every light sleep.

- Golden times: messages 2 and 3 are about 30 us later, 4 and 5 about 56 us
  later. States, clocks and order stay.
- Wi-Fi sleep example: after the 7 s light sleep, the main task prints
  "woke 4" about 0.1 ms later than before. The event task prints
  "wifi: disconnected 200" first then. Before: woke at 9221.36 ms,
  disconnected at 9222.06 ms. After: disconnected at 9221.48 ms, woke at
  9223.56 ms (it waits for the UART). The margin is about 0.1 ms; in one of
  six test runs with the fix one still got the old order.

## Golden times

| Message | Now (dev) | With 0026 |
|---|---|---|
| 2 `cpu active 80000000` | 31106844000 | 31136452000 |
| 3 `cpu active 40000000` | 31859304000 | 31889172000 |
| 4 `cpu active 80000000` | 41858252000 | 41914800000 |
| 5 `cpu active 160000000` | 49984280000 | 50040280000 |

Messages 0, 1 unchanged; 6 to 9 are `*` and pass their UART checks (S
51275 us, W 61229 us, C 61230 us).

## Tests

| Command | Result (summary line) |
|---|---|
| C1 `cargo test --release --locked -p lohuwika-emu --test esp32 -- sleep::speed_medium::light_sleep_keeps` | 1 passed |
| C2 same on QEMU without 0026 | fails: `[40000000, 80000000]` before the second sleep |
| C3 probe with `CONFIG_ESP_DEFAULT_CPU_FREQ_MHZ_80=y` | `probe freq=80000000 ccount_mhz=79` after both sleeps; power messages 80 MHz |
| C4 probe at 160 MHz | `probe freq=160000000 ccount_mhz=159` after both sleeps |
| C5 `power_states_of_waiti_and_clock` | fails: power message 2 at 31136452000 (decision) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 --no-fail-fast -- --test-threads=3` (before the dev merge) | 198 passed; 3 failed; 11 ignored. Failed: C5 and the two `wifi::speed_medium::sleep_turns_the_radio_off_*` |
| sleep example on 0026 | first sleep 49664 us, second 50024 us (all `sleep::` tests pass) |
| `cargo test --release --locked -p lohuwika-emu-bridge` (abi, matrix, protocol, target, wifi) | all pass |

No full run yet: no merge before the decision.

## Test changes

None yet. Planned: TC-094-1 (golden times), TC-094-2 (Wi-Fi line order),
only with Henry's answer.

## Open problems

- The ESP32-S3 still starts at PLL 80 MHz in the registers, the chip at the
  crystal (emu#053 note).
