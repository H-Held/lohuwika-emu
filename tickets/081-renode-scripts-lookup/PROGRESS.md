# 081 - Progress

Updated: 2026-12-24 22:00 UTC

## State

Implementation and tests done (commit 46c83db). Full run before merge pending.

## Next step

Full test run, then merge.

## Decisions and assumptions

- 2026-12-24: the lookup runs after the firmware check, so the existing `EMU008`, `EMU020` and `EMU019` tests in a temp folder keep their order.

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --lib renode` | `ok. 10 passed` |
| `cargo test --release --locked -p lohuwika-emu --test stm32 -- --skip speed_medium` | `ok. 10 passed` |
| `... --test stm32 -- speed_medium::platform_files` alone, 3 runs | ok in 42.7 s, 71.7 s, 31.4 s (load 11 to 13); one run failed with the advance timeout at load 13 |
| same with the old lookup (`absolute(RENODE_DIR)`) | fails: `EMU010: 'downloads/renode/renode' exited with code 0 before the handshake` |

## Test changes

None.

## Open problems
