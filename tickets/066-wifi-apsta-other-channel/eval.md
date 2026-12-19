# 066 - Wi-Fi: station cannot join when the own access point uses another channel - Eval

## Setup

`cargo test --release --locked -p lohuwika-emu-bridge --test wifi`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `mode` 3, own access point on channel 1, join a network on channel 6 | `StaConnected` with channel 6; fails on base (reason 2) |
| C2 | R2 | positive | after C1 a second emulator node scans channel 6 and joins the own access point | found on channel 6, both report connected |
| C3 | R2 | negative | after C1 the second node scans channel 1 | own access point not found |
| C4 | R1 | negative | as C1 with a wrong passphrase on a WPA2 network | `StaDisconnected` with reason 15, own access point still found |
| C5 | R3 | positive | existing tests of `bridge/tests/wifi.rs` | pass unchanged |

## Required tests

- `bridge/tests/wifi.rs`, all fast tests, `speed_medium` Wi-Fi tests of the `esp32` test binary.

## Done when

- All checks and required tests pass.
