# 085 - Progress

Updated: 2026-12-25 02:10 UTC

## State

Started. Branch from `origin/dev` at `2344c7b`.

## Next step

Write the failing CLI test for C2, then the fix in `bridge/src/module.rs`
and `bridge/src/qemu.rs`.

## Decisions and assumptions

- 2026-12-25: pads without module pin stay hard coded in `Module`, like
  `Module::reserved` (decision of emu#078: no runtime parse in the target).
  `target_agrees_with_the_matrix` compares them with `not_led_out` (R4).

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None yet.

## Open problems
