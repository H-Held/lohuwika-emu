# 084 - Chip matrix loader: wrong checks for large numbers - Eval

## Setup

`cargo test --locked -p lohuwika-emu-bridge --test matrix` (debug build: it
finds the overflow panics) and the same with `--release`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | negative | parse `esp32.toml` with `entry_bytes = 65536`, `entries_per_page = 65536` (debug and release) | `EMU090` with the storage text of R1, no panic |
| C2 | R1 | positive | built-in files | load as before (`loads_both_chips`) |
| C3 | R2 | positive | `adc = [1, 106]` on GPIO4 | no repeat error; any other result is about the unit or channel, not a repeat |
| C4 | R2 | negative | `adc = [2, 1]` on GPIO4 | `adc: GPIO4 repeats the channel of another GPIO (line <n>)` |
| C5 | R3 | negative | `adc = [50000000, 0]` on GPIO4, debug build | `adc: GPIO4 names a unit the chip does not have`, no panic |
| C6 | R4 | negative | `schema = --1` | `syntax: expected a string, integer, boolean or array (line 10)` |
| C7 | R4 | positive | `a = -4`, `a = +3`, `a = 0` in the TOML unit test | parse as before |

## Required tests

- `cargo test --release --locked -p lohuwika-emu-bridge --test matrix`
- `cargo test --locked -p lohuwika-emu-bridge --lib matrix`

## Done when

- All checks and required tests pass. C1 and C5 fail before the fix in a
  debug build.
