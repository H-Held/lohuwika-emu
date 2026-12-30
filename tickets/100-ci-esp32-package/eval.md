# 100 - CI package jobs: ESP32 ROMs and examples - Eval

## Setup

GitHub Actions, workflow `rust.yml` started by hand (`workflow_dispatch`) on
the ticket branch.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | job `package`, step "Run the package in a fresh Ubuntu 22.04 without network" | `test result: ok. 6 passed; 0 failed` |
| C2 | R1 | negative | locally: `package_run --ignored package_runs_esp32_blink_offline` without `ESP32_ROM_APP_PATH` | fails with `offline run needs ESP32_ROM_APP_PATH (emu#043)` |
| C3 | R2 | positive | job `package-windows`, `unzip -l` of the archive | `examples/esp32/blink.bin` listed |
| C4 | R2 | negative | `package_windows` test with `downloads/examples/esp32/blink.bin` removed (pwsh) | `package: missing downloads/examples/esp32/blink.bin; run scripts/build-examples-esp32.sh` |

## Required tests

- `package_windows`, `package` and all fast tests.

## Done when

- All checks and required tests pass.
