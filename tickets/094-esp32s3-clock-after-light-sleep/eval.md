# 094 - ESP32-S3: after a light sleep the CPU runs at 80 MHz instead of its clock - Eval

## Setup

```sh
sh scripts/build-qemu.sh
sh scripts/build-examples-esp32.sh
cargo build --release --locked
```

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | new test on `examples/esp32s3/sleep`: `power` messages of the first light sleep | the last `active` message before the next `light_sleep` has `clock_hz` 160000000 |
| C2 | R1 | negative | same test on QEMU without the new patch | the message has 80000000, the test fails |
| C3 | R1 | negative | temporary copy of the example with `CONFIG_ESP_DEFAULT_CPU_FREQ_MHZ_80=y` | 80000000 after the sleep: the clock is not fixed at 160 MHz |
| C4 | R2 | positive | firmware prints `esp_clk_cpu_freq()` after the sleep | 160000000 |
| C5 | R2 | negative | `cargo test --release --locked -p lohuwika-emu --test esp32 -- power_states_of_waiti_and_clock` | passes, or a change of the golden times has Henry's decision |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test esp32 -- sleep:: power_states_of_waiti_and_clock`

## Done when

- All checks and required tests pass.
