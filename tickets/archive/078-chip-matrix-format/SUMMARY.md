# 078 - Summary

- Result: done. Chip matrix files `bridge/data/matrix/esp32.toml` (34 GPIOs,
  9 modules) and `esp32s3.toml` (45 GPIOs, 11 modules): every GPIO with its
  functions, memory, NVS in flash, ADC, LEDC, UART defaults, modules; every
  entry with its source. Loader `lohuwika_emu_bridge::matrix` with schema
  check, `EMU090`. Format `docs/chip-matrix.md`, rule in `docs/TESTING.md`.
  The target follows the real chips: ESP32 without GPIO20, module pins per
  module datasheet.
- Merged into: dev
- Version impact: Y (new data files and library API; ESP32 GPIO20 removed)
- Last complete progress: commit `2686fa3`, `tickets/078-chip-matrix-format/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-24 | Own strict TOML subset parser, no crate | Few dependencies (THIRD_PARTY.md); every accepted file is still valid TOML |
| 2026-12-24 | Sources: `[sources.<id>]` (title + version, or ESP-IDF file + tag), entries cite `"<id> <section or symbol>"`, functions cite their pin rule in `[function.<name>]` | R2 per entry without repeating long titles |
| 2026-12-24 | Error text `matrix <file>: <field>: <reason> (line <n>)` | Small deviation from the ticket text: the line suffix lets users find the entry |
| 2026-12-24 | ESP32 GPIO20 removed from matrix, 045 table and target (TC-078-1) | ESP32 Series Datasheet v5.3 Table 2-1, section 4.8.1: 34 GPIOs; ticket edge case |
| 2026-12-24 | Module pins per module (TC-078-2): ESP32-WROOM-32E `r2` only GPIO16, S3 GPIO26 only with PSRAM | WROOM-32E v2.1 Table 3 note 3; S3-MINI-1 v1.7 Table 3-1 note b; S3 datasheet v2.2 2.3.4. The 045 table had assumed GPIO16+17 and 26 for all |
| 2026-12-24 | 045 table moved unchanged (except TC-078-1) to `bridge/tests/reference/table_045.rs` | Shared by `qemu_reference.rs` and `bridge/tests/matrix.rs` (R4) |
| 2026-12-24 | `Module::reserved` stays hard coded; `target_agrees_with_the_matrix` compares target and matrix | No runtime parse in the target |
| 2026-12-24 | Function names: `uart-tx`/`uart-rx`, `spi-out`/`spi-in`, `i2c`, attributes `spi-mem`, `psram`, `octal-psram` | Direction matters on input-only pads; 045 bus lists map 1:1 |

## Rejected approaches

- Crate `toml` (+ serde, winnow, ...): 6 to 7 new packages for 2 data files.
- Keep GPIO20 as "PICO-V3 only": the emulated modules have no such pad; ticket asks for `P0002`.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `c7601c1`, after merging `origin/dev` with 081 and 053) | exit 0; summed: 678 passed, 0 failed, 6 ignored (`esp32` `ok. 159 passed; 0 failed; 6 ignored`, `matrix` `ok. 17 passed`) |
| `cargo test --release --locked -p lohuwika-emu-bridge --test matrix` | `ok. 17 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu --test esp32 validation_pins` (QEMU) | `ok. 5 passed; 0 failed` (27 s) |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | all ok |

eval.md C1 to C10: tests `loads_both_chips`, `missing_pin_refused`, `every_entry_has_source`,
`entry_without_source_rejected`, `valid_file_loads_from_disk`, `unknown_function_rejected`,
`agrees_with_045_table`, `matrix_detects_table_difference`, `docs_name_the_rule_and_the_format`,
`links_in_matrix_docs_are_valid` + `link_check_finds_a_broken_link`. The link check is in
`bridge/tests/matrix.rs` (hygiene has none).

## Test changes

- TC-078-1: ESP32 pin list without GPIO20 (`qemu.rs`, 045 table, `validation_pins.rs`).
- TC-078-2: module pins per module (`qemu_reference.rs`, `validation_pins.rs`).
- Both in docs/TEST_CHANGES.md and on the board; own commits with `Test-Change` trailer.

## Open points

- Pads without module pin (`not_led_out`: ESP32 GPIO37, GPIO38 on WROOM-32E and
  WROVER-E; S3-WROOM-1 GPIO26 without PSRAM, GPIO33, GPIO34) are still offered by
  `serve --module`. Candidate bug ticket.
- No CLI command reads a matrix file yet (`EMU090` is library only).
- STM32, AVR matrices: later tickets.
- 079 and 080 set to `ready`.
