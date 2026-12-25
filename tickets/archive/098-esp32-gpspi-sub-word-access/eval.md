# 098 - ESP32, ESP32-S3: 8 and 16 bit access to the SPI2 registers - Eval

## Setup

```sh
sh scripts/build-qemu.sh
sh scripts/build-examples-esp32.sh
cargo build --release --locked
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | both chips: `W0` = 0x11223344, then byte write 0xa5 at `W0 + 1`, read `W0` 32 bit and the byte | 0x1122a544 and 0xa5 |
| C2 | R1 | positive | same transfer of one byte after the byte write | MOSI shows the byte 0x44 (LSB of `W0`) as before |
| C3 | R1 | negative | same with the QEMU of `dev` before the fix | C1 fails (word 0x000000a5) |
| C4 | R2 | negative | 32 bit writes of the matrix run | `spi::*_byte_on_the_pins` and the `spi-*` cells pass unchanged |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test esp32 spi`
- the new tests of C1 to C3

## Done when

- All checks and required tests pass.
