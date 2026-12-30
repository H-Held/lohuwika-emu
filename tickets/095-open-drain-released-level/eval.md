# 095 - Endpoint reports a released open-drain pin as released - Eval

## Setup

```sh
cargo build --release --locked
sh scripts/build-qemu.sh
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | matrix firmware: `<pin> open-drain 1` with the capability agreed | the endpoint sends the released level for the pin |
| C2 | R2 | negative | `<pin> push-pull 1` and `<pin> open-drain 0` | levels 1 and 0, never released |
| C3 | R3 | negative | `<pin> open-drain 1` without the capability | level 1 as today; no unknown message |
| C4 | R1 | negative | released level in a session where the engine did not agree it | no released level is sent |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test esp32 matrix`

## Done when

- All checks and required tests pass.
