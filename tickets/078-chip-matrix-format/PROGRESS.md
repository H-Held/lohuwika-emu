# 078 - Progress

Updated: 2026-12-24 23:40 UTC

## State

Matrix files, loader (`bridge/src/matrix.rs`, `matrix/toml.rs`), `EMU090`,
tests (`bridge/tests/matrix.rs`, `qemu_reference.rs` target against matrix),
docs (`docs/chip-matrix.md`, `docs/TESTING.md`), changelog done. Target fixes
TC-078-1 (GPIO20) and TC-078-2 (module pins). Sources: ESP32 Series Datasheet
v5.3, ESP32-S3 Series Datasheet v2.2, module datasheets (ESP32-WROOM-32E
v2.1, ESP32-WROVER-E v2.4, ESP32-S3-WROOM-1 v1.8, ESP32-S3-MINI-1 v1.7),
ESP-IDF v6.1.1 `soc` headers.

## Next step

QEMU test `cli/tests/esp32.rs` (validation_pins), then merge `origin/dev`,
full run, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-24: own strict TOML subset parser, no new crate. Reason: the
  project keeps dependencies minimal (THIRD_PARTY.md); the files stay valid
  TOML.
- 2026-12-24: ESP32 GPIO20 is not in the matrix (ESP32 Series Datasheet v5.3
  Table 2-1 has no GPIO20; ticket edge case). The target drops it too.
- 2026-12-24: ESP32-WROOM-32E with PSRAM uses only GPIO16 for the PSRAM
  (module datasheet v2.1, Table 3 note 3). ESP32-S3-MINI-1-N8 keeps GPIO26
  free; N4R2 uses it for PSRAM (module datasheet v1.7, Table 3-1 note b).

- 2026-12-24: errors `matrix <file>: <field>: <reason> (line <n>)`; the
  line suffix is added to the ticket text. Reason: a user finds the entry.
- 2026-12-24: the 045 table moved unchanged (except TC-078-1) to
  `bridge/tests/reference/table_045.rs`, used by both the unit tests and
  `bridge/tests/matrix.rs`.
- 2026-12-24: `Module::reserved` stays hard coded; a unit test compares it
  with the matrix. Reason: no runtime parse in the target.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge` | all ok (lib `132 passed`, `matrix` `17 passed`) |

## Test changes

TC-078-1 (GPIO20), TC-078-2 (module pins): docs/TEST_CHANGES.md.

## Open problems

- Module pads not led out (`not_led_out`) are still offered by the target.
