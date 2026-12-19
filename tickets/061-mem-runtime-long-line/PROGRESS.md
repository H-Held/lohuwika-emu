# 061 - Progress

Updated: 2026-12-19 11:07 UTC

## State

Fix and tests done, local only. No lock set yet, nothing pushed.

## Next step

Set the lock on `dev`, push the branch, run `eval.md`, merge.

## Decisions and assumptions

- 2026-12-19: exactly 512 bytes without the newline is a report; a carriage return counts as a byte.

## Tests

| Command | Result (summary line) |
|---|---|
| new tests on base code | 2 failed (bug shown) |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 359 passed, 0 failed, 3 ignored |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

None.

## Open problems

- Medium and slow tests not run.
