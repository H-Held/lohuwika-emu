# 091 - Progress

Updated: 2026-12-25 03:50 UTC

## State

Started. Reading ESP-IDF v6.1.1 `sleep_modes.c` and measuring the wake-up
path in the emulator.

## Next step

Measure where the first light sleep loses its time.

## Decisions and assumptions

- 2026-12-25: ESP-IDF v6.1.1 uses 382 us (`DEFAULT_SLEEP_OUT_OVERHEAD_US`)
  and 133 us (`DEFAULT_HARDWARE_OUT_OVERHEAD_US`) for the ESP32-S3, not 318
  and 56 (those are the ESP32-C6 and C5 values named in `rd.md`).

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None yet. Planned: TC-063-2 "Skip removed by".

## Open problems
