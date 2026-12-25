# 091 - ESP32-S3: the first light sleep with timer wake-up is 1 % short - Eval

## Setup

```sh
sh scripts/build-qemu.sh
sh scripts/build-examples-esp32.sh
cargo build --release --locked
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release --locked -p lohuwika-emu --test esp32 -- --exact sleep::speed_medium::gap_first_light_sleep_lasts_the_set_time` | passes without `#[ignore]`: `timer ... us=` within 49500 to 50500 |
| C2 | R1 | negative | `git diff origin/dev...HEAD -- cli/tests/esp32/sleep.rs` | the check and the 1 % of the gap test are unchanged, only `#[ignore]` is removed |
| C3 | R2 | positive | `... -- --exact sleep::speed_medium::light_sleep_with_timer_lasts_the_set_time` | passes |
| C4 | R2 | negative | firmware with a 100 ms timer wake-up (temporary copy of the example) | the test fails with the 50 ms expectation: the check measures the time |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test esp32 -- sleep::`

## Done when

- All checks and required tests pass.
