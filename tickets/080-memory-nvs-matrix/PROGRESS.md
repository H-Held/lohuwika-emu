# 080 - Progress

Updated: 2026-12-25 01:30 UTC

## State

Started. Plan: new firmware `examples/<chip>/memory` (component
`examples/components/lohuwika_memory`), host test
`cli/tests/esp32/memory_matrix.rs` driven by the matrix files.

## Next step

Write firmware and host test, build, measure.

## Decisions and assumptions

- 2026-12-25: own firmware `memory` instead of more commands in `validate`:
  `validate.bin` is shared by running tests of other worktrees; a custom
  partition table (data partition at the end of the 4 MiB image) is needed.

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems

None yet.
