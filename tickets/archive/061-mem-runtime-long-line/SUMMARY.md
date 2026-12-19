# 061 - Summary

- Result: A UART0 line longer than 512 bytes is no report.
- Merged into: dev
- Version impact: Z
- Last complete progress: commit `a0caafd`, `tickets/061-mem-runtime-long-line/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | Exactly 512 bytes without the newline is a report; a carriage return counts as a byte | limit as documented at `LINE_MAX` |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| new tests on base code | 2 failed (bug shown) |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 365 passed, 0 failed, 3 ignored |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

None.

## Not verified, open points

- Medium and slow tests not run (not named in `eval.md`); Windows only in CI.
