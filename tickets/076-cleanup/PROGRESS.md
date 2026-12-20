# 076 - Progress

Updated: 2026-12-20

## State

Base `fe7def5`. Review done, 7 findings refactored. Findings with file, kind and
result: `docs/reviews/2026-12-20-076-cleanup.md`.

## Next step

Full run, then `SUMMARY.md` and merge.

## Decisions and assumptions

- 2026-12-20: files changed on the branch of a locked ticket count as locked.
- 2026-12-20: no CRC table: measured, no gain.

## Rejected approaches

- CRC table in `wifi/frame.rs`: 178 to 183 ms, before 178 to 181 ms.

## Tests

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| bridge `--lib`, `ble`, `espnow`, `wifi` | 126, 11, 9, 31 passed, 0 failed |

## Test changes

None. `uart_until` in `cli/tests/esp32/ble.rs` is a moved loop, asserts unchanged.

## Open problems

None.
