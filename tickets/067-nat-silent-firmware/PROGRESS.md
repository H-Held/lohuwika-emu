# 067 - Progress

Updated: 2026-12-19 UTC

## State

Fix and tests done (`bridge/src/wifi/net.rs`), limit in `docs/wifi.md`.

## Next step

All fast tests, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-19: 150 repeats without back-off = 30 s, same as the idle limit of
  UDP flows. Back-off would change other retransmission behaviour (out of scope).
- 2026-12-19: no reset to the firmware at the end (R1: no more frames). A late
  segment gets the reset that every segment without a flow gets.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --lib wifi::net`, base code | 2 passed, 3 failed (18000 frames each) |
| same, with fix | 5 passed, 0 failed |

## Test changes

None.

## Open problems

None.
