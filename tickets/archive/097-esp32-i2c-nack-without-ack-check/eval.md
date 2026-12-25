# 097 - ESP32, ESP32-S3: I2C write after an address NACK without ack check - Eval

## Setup

```sh
sh scripts/build-qemu.sh
sh scripts/build-examples-esp32.sh
cargo build --release --locked
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `esp32`: write 0x10 (no device), then data 0x90, 0x91, ack check off | the pins show 3 bytes and a stop; the `tmp105` gets no transfer (its register unchanged, read back after) |
| C2 | R1 | negative | same with the QEMU of `dev` before the fix | the check of C1 fails |
| C3 | R2 | negative | same write with ack check on | `ACK_ERR` and a stop after the address, as today |
| C4 | R3 | positive | command list `WRITE` (address, ack), `END`, then `WRITE` with `BYTE_NUM` 0, `STOP` | no edge on SCL or SDA between the `END` and the stop condition |
| C5 | R3 | negative | same on the QEMU of `dev` before the fix | an edge of both lines at the same time is found |
| C6 | R4 | positive | `esp32` at 20 kHz (stop hold about 2000 cycles) | SDA rises `I2C_SCL_STOP_HOLD_TIME` cycles (within 1 %) after SCL at the stop |
| C7 | R4 | negative | same on the QEMU of `dev` before the fix | the time is cut to the value & 0x3ff and C6 fails |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test esp32 matrix`
- the new tests of C1 to C7

## Done when

- All checks and required tests pass.
