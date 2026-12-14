# 058 - CI red since 045 - Eval

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | CI macos-15, windows-2025 | job "Test" green, `validation_pins` not listed |
| C2 | R1 | negative | Linux emulators job | `validation_pins::speed_medium` tests run and pass |
| C3 | R2 | positive | CI ubuntu "Test" job (after Henry's answer) | `nvs_rewrites...` not run, job green |

## Required tests

- `cargo test --workspace --release -- --skip speed_medium --skip speed_slow`.

## Done when

- All checks pass.
