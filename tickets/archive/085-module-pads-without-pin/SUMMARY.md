# 085 - Summary

- Result: done. With `--module`, pads in `not_led_out` of the chip matrix
  offer no mode in `hello` (R1). `pinmap` refuses them with `P0010`
  `invalid value for 'pin' in 'pinmap': <pin> has no pin on module
  '<module>'`, exit code 1 (R2). Flash and PSRAM keep their text and come
  first. Without `--module`, and on modules that bring the pad out, nothing
  changes (R3). `target_agrees_with_the_matrix` also compares `not_led_out`
  (R4). Code: `Module::has_no_pin` (`bridge/src/module.rs`), `pin_caps` and
  `pin_refused` (`bridge/src/qemu.rs`).
- Merged into: dev
- Version impact: Z (bug fix)
- Last complete progress: commit `eb559fd`, `tickets/085-module-pads-without-pin/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | Pads hard coded in `Module::has_no_pin`, compared with the matrix by a test | Same as `Module::reserved` (emu#078 decision: no runtime parse in the target) |
| 2026-12-25 | Error text of R2 as assumed in `rd.md` | Follows the emu#049 text; no protocol change (`P0010` exists) |
| 2026-12-25 | Required test `--lib qemu_reference` run as `--lib qemu::reference` | The `rd.md` filter matches 0 tests; the module path is `qemu::reference` |

## Rejected approaches

- Read `not_led_out` from the matrix at runtime: TOML parse on every `serve`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 pads_with`, before the fix | `FAILED. 1 passed; 2 failed` (C1: GPIO37 offered `["in", "adc"]`; C2: no error) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 validation_pins` | `ok. 8 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu-bridge --lib qemu::reference` | `ok. 21 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu-bridge --test matrix` | `ok. 19 passed; 0 failed` (after merging 084) |
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `0e63036`, after merging `origin/dev` with 080, 092, 056) | exit 0; summed: 731 passed, 0 failed, 12 ignored (`esp32` `ok. 197 passed; 0 failed; 12 ignored`); `nvs_rewrites_and_sector_erases_keep_working` ok |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | all ok |

eval.md: C1 `pads_without_module_pin_offer_no_mode`, C2
`pads_without_module_pin_are_refused` (also GPIO38, GPIO34, GPIO26), C3
`pads_with_a_pin_on_the_module_still_work`, C4 `target_agrees_with_the_matrix`,
C5 `target_check_finds_a_changed_not_led_out` (both directions; new test, the
old `target_check_finds_a_changed_matrix` is unchanged).

## Test changes

- TC-085-1: `module_refuses_its_flash_and_psram_pins` and
  `every_module_starts_and_lists_the_chip_pins` also expect no mode on the
  `not_led_out` pads (R1). Reference: the matrix file. Recorded in
  docs/TEST_CHANGES.md, board, test comments, commit `e7ed7e3`.

## Open points

- None for this ticket. `docs/chip-matrix.md`, `docs/memory.md`,
  `docs/esp32-validation.md`, `cli/README.md` describe the new refusal.
