# 084 - Chip matrix loader: wrong checks for large numbers

- Status: in-progress
- Difficulty: easy (three checks in one loader, unit tests only)
- Task: none
- Requested by: cleanup 083 (F3, F4, F5)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/084-matrix-number-checks
- Merge into: dev
- Needs: none
- Related: 078, 083
- Decision: none
- Version impact: Z

## Goal

`matrix::load` reads user files. Large numbers in such a file must give
`EMU090` with the right reason. Today they panic in a debug build, are
accepted in a release build, or give a wrong reason. Found by cleanup 083
with throwaway tests on `dev` `361a4a6`.

## Requirements

- R1: `[storage]` with `entry_bytes = 65536` and `entries_per_page = 65536`
  is refused with `matrix esp32.toml: storage: sizes do not fit: partition
  must be whole sectors, entries must fit a sector (line <n>)`. Today: panic
  `attempt to multiply with overflow` at `bridge/src/matrix.rs`
  (`entry_bytes * entries_per_page`) in a debug build; the release build
  accepts the file, because the product wraps to 0.
- R2: ADC channels repeat only if unit and channel are both equal. Today
  the key is `unit * 100 + channel`: `adc = [1, 106]` on GPIO4 of
  `esp32.toml` gives `adc: GPIO4 repeats the channel of another GPIO`,
  because GPIO14 has `[2, 6]`.
- R3: `adc = [50000000, 0]` on GPIO4 gives `adc: GPIO4 names a unit the chip
  does not have` in debug and release builds. Today: panic `attempt to
  multiply with overflow` in a debug build (same key as R2).
- R4: a value `--1` (or `+-1`) is refused with `syntax: expected a string,
  integer, boolean or array (line <n>)`. Today the reason is `integer '--1'
  out of range`.

## Edge cases and errors

- Values that fit stay accepted: both built-in files load unchanged.
- A real repeat (`adc = [2, 1]` on GPIO4, as GPIO0) stays refused with the
  current text (test `schema_errors_name_field_and_reason`).

## Affected areas

- `bridge/src/matrix.rs`: storage size check, channel uniqueness.
- `bridge/src/matrix/toml.rs`: integer syntax.
- `bridge/tests/matrix.rs` or unit tests: the new cases.
- `CHANGELOG.md`: entry (Z).

## Out of scope

- Other error texts, the file format, the built-in files.

## Decisions and assumptions

- 2026-12-25: R1 uses the existing storage text, R3 the existing unit text,
  R4 the existing syntax text. No new text needed. (assumed)
