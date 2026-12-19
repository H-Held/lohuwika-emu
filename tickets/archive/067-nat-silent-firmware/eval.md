# 067 - Wi-Fi NAT: TCP flow to a silent firmware never ends - Eval

## Setup

`cargo test --release --locked -p lohuwika-emu-bridge`

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R3 | negative | SYN, then silence for one simulated hour | frames limited, no flow left, `next_poll` is `None`; fails on base |
| C2 | R1, R3 | negative | handshake, host sends data, firmware silent | as C1, host sees the connection end; fails on base |
| C3 | R2 | positive | firmware acknowledges just before the limit, several times | all bytes arrive once, flow open |
| C4 | R1 | positive | handshake, both sides silent for one hour | flow still open, no frames |
| C5 | R1 | positive | after C1 a new SYN with the same ports | SYN-ACK, connection works |

## Required tests

- All fast tests.

## Done when

- All checks and required tests pass.
