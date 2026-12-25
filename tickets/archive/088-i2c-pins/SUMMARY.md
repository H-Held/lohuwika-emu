# 088 - Summary

- Result: done, both chips. An I2C master drives SCL and SDA on its GPIO
  matrix pins: start, 8 bits and the acknowledge clock per byte, stop, at
  the timing of its registers (100 kHz probe: 10 us per clock). The
  ESP32-S3 machine has I2C0 and I2C1 (ESP32 model with ESP32-S3
  registers). QEMU patch `qemu/patches/0027-esp32-i2c-pins.patch`. The
  `i2c` cells of the matrix run pass; `esp32_gap_088`, `esp32s3_gap_088`
  run without `#[ignore]`, `i2c_today` is removed (TC-088-1).
- Merged into: dev
- Version impact: Z (emulator fix, tests, docs)
- Last complete progress: commit `423cbb3`, `tickets/088-i2c-pins/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | Patch the upstream model `hw/i2c/esp32_i2c.c`, property `s3` for the ESP32-S3 registers (opcodes, 8 commands, `I2C_SCLK` divider, FSM reset, bus clear done at once) | The ESP32 machine embeds `Esp32I2CState` and keeps its `tmp105`; one model for both chips |
| 2026-12-25 | Logical transfer at `TRANS_START` against the QEMU I2C bus; lines, interrupts, RX bytes, done bits and `BUS_BUSY` played later by a timer | ACK decisions stay with the QEMU bus devices; the firmware sees the bus time |
| 2026-12-25 | Pins report the master's own drive (released: 1); a NACK where an ACK is expected ends with a stop | The pad does not drive the slave's bits; ESP-IDF waits for the bus to go idle after a NACK |
| 2026-12-25 | The model chains the GPIO `signal_wave` callback (LEDC first) | No GPIO file touched (086 and 087 changed it) |
| 2026-12-25 | icount: the timer stays at `now` while a change is reported, then moves to the next step | Arming the earliest timer with idle cores makes the clock jump at once; the bridge arms its own timer during the report |
| 2026-12-25 | Patch number 0027 (planned 0026) | 0023 to 0026 belong to 091, 086, 087 and 094 (094's branch) |
| 2026-12-25 | No split: both chips in this ticket | Both pass with one model |

## Rejected approaches

- Report, then arm the timer: during the report the clock jumped to the
  next FreeRTOS tick (1 ms); the ESP32 lost the rest of the probe.
- Arm, then report: the clock jumped before the report; edges one step late.
- A new hook model: the ESP32 machine struct and its `tmp105` bus would change.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `c2f2f1e`, after merging `origin/dev` with 086, 087, 091) | exit 0; summed: 755 passed, 0 failed, 5 ignored (`esp32` `ok. 210 passed; 0 failed; 5 ignored`) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix -- --include-ignored` (before the merge of 087) | 088 cells: `esp32_gap_088`, `esp32s3_gap_088`, `i2c::*_address_probe_on_the_pins`, `the_i2c_cells_of_088_run` ok; the other gap tests fail as expected |
| same `i2c` tests, QEMU of `dev` without 0027 | `address_probe` fail (`esp32: ... no start condition (SDA falls while SCL is high)`), `i2c_today` ok |
| `cargo fmt --check`, clippy `-D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok` |

C1: gap tests. C2: `ok 261` (`ESP_ERR_NOT_FOUND`) within the 2 s cell limit
in `i2c::*_address_probe_on_the_pins`. C3: `i2c_today` failed with 0027
(`left: [(36702454000, 1), (36766786000, 0), ...] right: []`), then removed.
New: the probe decoded from the edges (start, 0x78, NACK, stop, period 10 us
within 1 %, no edge on GPIO5); `an_i2c_wire_without_start_or_stop_is_refused`
(decoder, negative).

## Test changes

TC-088-1: gap tests of 088 without `#[ignore]`, `i2c_today` removed, `i2c`
in `fixed()`, new `the_i2c_cells_of_088_run`.

## Open points

- No device on the host side can answer (ACK or data from the pins): needs
  a device model or GPIO inputs to the I2C model (rd.md: later ticket).
- Fractional divider (ESP32-S3) and clock stretching are not modelled.
- `tx_lsb_first`, `rx_lsb_first` are ignored (MSB first always).
- Load: `memory_matrix::*` failed once with `Timeout during advance` while
  another full run ran (load 13 to 20); green alone.
