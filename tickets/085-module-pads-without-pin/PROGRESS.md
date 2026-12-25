# 085 - Progress

Updated: 2026-12-25 02:45 UTC

## State

Fix, tests, docs done (commits `bc8edf9`, `e7ed7e3`, `caaa198`). Affected
tests green. Next: merge `origin/dev`, full run, merge.

## Next step

Full run under the shared hold lock, then SUMMARY.md and merge into `dev`.

## Decisions and assumptions

- 2026-12-25: pads without module pin stay hard coded in
  `Module::has_no_pin`, like `Module::reserved` (decision of emu#078: no
  runtime parse in the target). `target_agrees_with_the_matrix` compares
  them with `not_led_out` (R4).
- 2026-12-25: the required test filter `--lib qemu_reference` matches 0
  tests (module path is `qemu::reference`). Run as `--lib qemu::reference`.

## Rejected approaches

- Read `not_led_out` from the matrix at runtime: the target would parse
  TOML on every `serve`; emu#078 decided against it.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 pads_with` before the fix | `FAILED. 1 passed; 2 failed` (C1: GPIO37 `["in", "adc"]`; C2: no error) |
| same after the fix, `validation_pins` | `ok. 8 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu-bridge --lib qemu::reference` | `ok. 21 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu-bridge --test matrix` | `ok. 17 passed; 0 failed` |

## Test changes

- TC-085-1: `module_refuses_its_flash_and_psram_pins` and
  `every_module_starts_and_lists_the_chip_pins` also expect no mode on the
  `not_led_out` pads (R1). Evidence and proof: docs/TEST_CHANGES.md.

## Open problems

None.
