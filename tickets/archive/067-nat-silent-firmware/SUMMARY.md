# 067 - Summary

- Result: a NAT TCP flow whose firmware side is silent ends after 150 repeats
  (30 s): host socket closed, no more frames, no more polls.
- Merged into: dev
- Version impact: Z
- Last complete progress: commit `d4f29f2`, `tickets/067-nat-silent-firmware/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | 150 repeats, 200 ms apart, no back-off | 30 s like the idle limit of UDP flows; back-off would change other retransmission behaviour (out of scope) |
| 2026-12-19 | No reset to the firmware at the end | R1: no more frames; a late segment gets the usual reset for a segment without flow |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --lib wifi::net` on base code | 2 passed, 3 failed (18000 frames each: bug shown) |
| same, with fix (C1 to C5, FIN) | 5 passed, 0 failed |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 375 passed, 0 failed, 3 ignored |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

None.

## Not verified, open points

- `speed_medium` and `speed_slow` not run (not required); Windows not run.
