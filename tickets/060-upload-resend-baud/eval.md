# 060 - Upload: bytes sent again after a rollback keep 115200 baud - Eval

## Setup

`cargo test --workspace --release --locked -- --skip speed_slow`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | `UsbUart` with a fake inner adapter: upload at 921600, `discard_inputs_after` after the baud change | inner adapter gets the bytes again with baud 921600; fails on base (115200) |
| C2 | R1 | positive | same before the baud change | baud 115200, same times as first sent |
| C3 | R2 | positive | upload at 921600 with a rollback during `FLASH_DEFL_DATA` | `done`, flash MD5 equal |

## Required tests

- `upload` unit tests, `cli/tests/esp32/upload.rs` (speed_medium).

## Done when

- All checks and required tests pass.
