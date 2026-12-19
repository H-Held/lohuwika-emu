# 049 - Progress

Updated: 2026-12-19 15:00 UTC

## State

Code, tests and docs written. Not built yet.

## Next step

Build, run the pin tests, full test run, merge.

## Decisions and assumptions

- 2026-12-19: taken pins stay in `hello` without a mode. A pin missing there
  would be `P0002` (DRAFT 9.2), the ticket wants `P0010` with the reason.
- 2026-12-19: `in` is refused too, not only `out`: the pad is not free.
- 2026-12-19: PSRAM pins say `by the PSRAM`, flash pins `by the flash`.

## Tests

None yet.

## Test changes

- TC-049-1, TC-049-2: see `docs/TEST_CHANGES.md`.

## Open problems

- GPIO26 is refused on every ESP32-S3 module, as the ticket says. To check:
  the ESP32-S3-MINI-1 without PSRAM may have it on a module pin.
