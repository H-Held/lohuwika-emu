# 100 - Progress

Updated: 2026-12-30 19:20 UTC

## State

Both workflow changes and the `Need` line are in, as Henry decided (A). New test
`windows_package_without_the_esp32_example_stops` (C4).

## Next step

Batch with 094, full run, CI, package jobs by hand (`workflow_dispatch`), merge.

## Decisions and assumptions

- 2026-12-30: C4 is a permanent test in `cli/tests/package_windows.rs`. It needs `pwsh`, which only the Windows runner has.

## Tests

See the batch.

## Test changes

None.
