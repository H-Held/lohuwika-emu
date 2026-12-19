# 059 - Summary

- Result: `mem` ends at once on such a map (`EMU011`); numbers beyond 64 bits in a map give `EMU044`.
- Merged into: dev
- Version impact: Z
- Last complete progress: commit `aec655c`, `tickets/059-mem-map-region-hang/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | Region outside every window is skipped in the layout; `mem` gives `EMU011` (rule of emu#055), not `EMU044` | esp-idf-size 2.4.0 has the same endless loop (read in its source), so no reference result |
| 2026-12-19 | Region or section end at or above 2^64: `EMU044` | later sums cannot overflow |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| new tests on base code | 2 failed (bug shown) |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 362 passed, 0 failed, 3 ignored |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

None.

## Not verified, open points

- Medium and slow tests not run (not named in `eval.md`); Windows only in CI.
