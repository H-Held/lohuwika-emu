# 053 - ESP32-S3 CCOUNT at the CPU clock - Eval

## Setup

Linux, repository root (about 3 min for QEMU):

```sh
sh scripts/fetch-esp32.sh
sh scripts/build-qemu.sh
sh scripts/build-examples-esp32.sh
```

`T` = `cargo test --release --locked -p lohuwika-emu --test esp32`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `T gap_esp32s3_cycle_counter_runs_at_240_mhz` | 1 passed, 0 ignored: CCOUNT over 10 ms gives 240 +/- 2.4 MHz |
| C2 | R1 | negative | in a temporary copy of the repository remove the CPU clock patch of this ticket from `qemu/patches/`, rebuild QEMU, run C1 | fails, message shows about 40 MHz |
| C3 | R1 | negative | `T integer_wrap_float_double_and_instruction_time` | passes, `loop_us` still 790 to 820: only the counter rate changed, not the instruction time |

## Required tests

- `all` (ignored gap tests of other tickets stay ignored).

## Done when

- All checks and required tests pass.
