# 085 - `serve --module` offers pads that have no module pin - Eval

## Setup

`sh scripts/build-qemu.sh`, `sh scripts/build-examples-esp32.sh`, then the
commands of `docs/TESTING.md`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `hello` of `serve --target esp32 --module esp32-wroom-32e-n4` | GPIO37 and GPIO38 have no modes, GPIO36 and GPIO39 have `in` |
| C2 | R2 | negative | pinmap `GPIO37` `in` on `esp32-wroom-32e-n4`, `GPIO33` `out` on `esp32-s3-wroom-1-n8` | `P0010` with the text of R2, exit code 1 |
| C3 | R3 | positive | pinmap `GPIO37` `in` without `--module`; `GPIO26` `out` on `esp32-s3-mini-1-n8` (it has a module pin) | run, `bye`, exit code 0 |
| C4 | R4 | positive | `target_agrees_with_the_matrix` | passes |
| C5 | R4 | negative | matrix copy without GPIO37 in `not_led_out` | `target_check_finds_a_changed_matrix` names the module and GPIO37 |

## Required tests

- `cargo test --release --locked -p lohuwika-emu-bridge --lib qemu_reference`
- `cargo test --release --locked -p lohuwika-emu --test esp32 validation_pins`

## Done when

- All checks and required tests pass. C2 fails before the fix.
