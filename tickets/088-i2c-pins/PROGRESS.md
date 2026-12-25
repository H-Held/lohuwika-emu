# 088 - Progress

Updated: 2026-12-25 08:45 UTC

## State

Patch `0026-esp32-i2c-pins.patch` done for both chips (no split needed).
New tests `i2c::esp32_address_probe_on_the_pins`,
`i2c::esp32s3_address_probe_on_the_pins` (speed_medium) and
`an_i2c_wire_without_start_or_stop_is_refused` (fast) pass. The gap tests
`esp32_gap_088`, `esp32s3_gap_088` pass unchanged with `--ignored`.
QEMU is built in the ticket's own downloads tree (`downloads/esp32/qemu`
real, the rest symlinks to the shared tree).

## Next step

When emu#087 is on `dev` (its `fixed()` in `matrix.rs`): merge `dev`,
remove the `#[ignore]` of the 088 gap tests, list `i2c` in `fixed()`,
remove `i2c_today` (TC-088-1), docs, changelog, full run, merge.

## Decisions and assumptions

- 2026-12-25: patch number 0026. 0023, 0024 and 0025 belong to emu#091,
  emu#086 and emu#087. Checked: 0026 applies after 0001 to 0023 and also
  with 0024 and 0025 of their branches.
- 2026-12-25: patch the upstream model `hw/i2c/esp32_i2c.c` instead of a
  new hook model: the ESP32 machine embeds `Esp32I2CState` and keeps its
  `tmp105`; the ESP32-S3 gets two instances with property `s3`.
- 2026-12-25: the logical transfer runs at `TRANS_START` against the QEMU
  I2C bus (ACK decisions); lines, interrupts, RX bytes and done bits are
  played later by a timer at the register timing.
- 2026-12-25: the pins report the master's drive. ACK bits from QEMU bus
  devices are not shown on SDA (the pad does not drive them).
- 2026-12-25: the I2C model chains the GPIO `signal_wave` callback (LEDC
  before), so no GPIO file is touched (086 and 087 change it).
- 2026-12-25: icount: arming the earliest timer while the cores are idle
  makes the clock jump at once. The model keeps its timer at `now` during
  a report, then arms the next step. Without that the ESP32 lost the steps
  until the next FreeRTOS tick (1 ms).

## Rejected approaches

- Report, then arm the timer: during the report the bridge arms its timer
  and the clock jumped to the 1 ms tick (seen on the ESP32).
- Arm, then report: the clock jumped before the report; edges one step
  late.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 i2c` (QEMU of dev, before) | address probe tests fail: `esp32: ... no start condition`; `i2c_today` ok |
| same, QEMU with 0026 | `address_probe` 2 passed; `i2c_today` fails (C3, expected) |
| `cargo test ... --test esp32 gap_088 -- --ignored` | `ok. 2 passed; 0 failed` |

## Test changes

None yet. Planned TC-088-1 (gap tests without `#[ignore]`, `i2c_today`
removed).

## Open problems
