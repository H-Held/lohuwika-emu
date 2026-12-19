# 059 - Progress

Updated: 2026-12-19 11:07 UTC

## State

Fix and tests done, local only. No lock set yet, nothing pushed.

## Next step

Set the lock on `dev`, push the branch, run `eval.md`, merge.

## Decisions and assumptions

- 2026-12-19: R1: esp-idf-size 2.4.0 has the same endless loop (`_split_memory_regions`, read in its source), so no reference result. The region is skipped; `mem` then gives `EMU011` by the rule of emu#055, not `EMU044`.
- 2026-12-19: R3: end of a region or section at or above 2^64 gives `EMU044`.

## Tests

| Command | Result (summary line) |
|---|---|
| new tests on base code | 2 failed (bug shown) |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 362 passed, 0 failed, 3 ignored |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

None.

## Open problems

- Medium and slow tests not run.
