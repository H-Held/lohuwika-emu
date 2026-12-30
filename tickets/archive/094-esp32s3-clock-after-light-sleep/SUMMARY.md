# 094 - Summary

Merged: 2026-12-30 into `dev`. Version impact: Z.

## Result

After a light sleep the ESP32-S3 firmware runs at the clock it had before (160 MHz by default), not at 80 MHz. QEMU patch
`qemu/patches/0026-esp32s3-clock-read-back.patch`: `SYSTEM_SYSCLK_CONF` and `SYSTEM_CPU_PER_CONF` read the fields that the firmware
wrote. Needs a new QEMU build (`sh scripts/build-qemu.sh`). New test `sleep::speed_medium::light_sleep_keeps_the_cpu_clock`.

## Decisions

- 2026-12-30, Henry: A ([decision](../../../decisions/closed/2026-12-25-094-boot-times-and-wifi-line-order.md)). The four times were
  measured again after the merge of `dev` (patches 0024 to 0029): exactly the decided values.
- 2026-12-25: read-back of the writable fields, as on the chip; `CLK_XTAL_FREQ` and `CLK_DIV_EN` stay read-only.
- 2026-12-25: the reset values stay (PLL 80 MHz, CCOUNT 40 MHz, 0018).

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `bfd9f668` | 822 passed, 0 failed, 8 ignored (Linux, local) |
| CI 52804824884 at `bfd9f668` | Linux, Windows, macOS, emulators (with esp32-demo of LoHuWiKa `dev`), cargo deny: success |
| C1 `light_sleep_keeps` | pass |
| C2 the same on QEMU without 0026 (2026-12-25) | fails: 80000000 before the second sleep |
| C3, C4 probe firmware at 80 MHz and 160 MHz (2026-12-25, not committed) | 80000000 and 160000000 after both sleeps |
| C5 `power_states_of_waiti_and_clock` | pass with the decided times |

## Test changes

TC-094-1 (four boot times), TC-094-2 (order of two Wi-Fi lines), see [TEST_CHANGES.md](../../../docs/TEST_CHANGES.md). New test
`only_the_two_lines_after_the_long_sleep_may_swap`: every other order fails.

## Open points

- The ESP32-S3 still starts at PLL 80 MHz in the registers, the chip at the crystal (emu#053 note).

Last complete `PROGRESS.md`: commit df701f0.
