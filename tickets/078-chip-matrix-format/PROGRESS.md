# 078 - Progress

Updated: 2026-12-24 22:10 UTC

## State

Started. Sources checked: ESP32 Series Datasheet v5.3, ESP32-S3 Series
Datasheet v2.2, module datasheets (ESP32-WROOM-32E v2.1, ESP32-WROVER-E v2.4,
ESP32-S3-WROOM-1 v1.8, ESP32-S3-MINI-1 v1.7), ESP-IDF v6.1.1 `soc` headers.

## Next step

Matrix files, loader with `EMU090`, tests in `bridge/tests/matrix.rs`.

## Decisions and assumptions

- 2026-12-24: own strict TOML subset parser, no new crate. Reason: the
  project keeps dependencies minimal (THIRD_PARTY.md); the files stay valid
  TOML.
- 2026-12-24: ESP32 GPIO20 is not in the matrix (ESP32 Series Datasheet v5.3
  Table 2-1 has no GPIO20; ticket edge case). The target drops it too.
- 2026-12-24: ESP32-WROOM-32E with PSRAM uses only GPIO16 for the PSRAM
  (module datasheet v2.1, Table 3 note 3). ESP32-S3-MINI-1-N8 keeps GPIO26
  free; N4R2 uses it for PSRAM (module datasheet v1.7, Table 3-1 note b).

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None yet.

## Open problems
