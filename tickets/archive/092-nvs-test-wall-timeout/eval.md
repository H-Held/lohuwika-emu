# 092 - Test: NVS rewrite test times out under machine load - Eval

## Setup

```sh
cargo build --release --locked
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | the test while 8 busy loops run (`for i in $(seq 8); do (yes > /dev/null &); done`) | passes; virtual-time checks unchanged |
| C2 | R1 | negative | `git diff origin/dev...HEAD -- cli/tests/esp32/validation_runtime.rs` | counts 2000 and 300 and the result checks unchanged |
| C3 | R2 | negative | temporary firmware or bridge that never answers `advance` | fails with `Timeout during advance` within the named wall time |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test esp32 -- nvs_rewrites_and_sector_erases_keep_working`

## Done when

- All checks and required tests pass.
