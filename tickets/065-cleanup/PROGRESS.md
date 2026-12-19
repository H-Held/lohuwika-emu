# 065 - Progress

Updated: 2026-12-19 12:15 UTC

## State

Review running. Base: `7a3d6b0`. Refactor started (F2).
Read so far: `line_child.rs`, `script.rs`, `qemu.rs`, `protocol/endpoint.rs`
(changes since 057), `wifi/frame.rs`, `wifi/net.rs`, `wifi/world.rs` (first
900 lines).

## Next step

Read the rest of `wifi/world.rs`, `wifi/msg.rs`, `radio/config.rs`, `rtl.rs`,
`mem/`, `qemu/hooks/`, `renode/`, `simavr/bridge.c` and the tests. Then refactor.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `bridge/src/qemu.rs` | other | `Chip::strapping` is only read by tests (`allow(dead_code)` outside tests) | kept: `qemu_reference.rs` checks the chip data against the reference with it |
| F2 | `bridge/src/qemu.rs`, `upload/md5.rs`, `wifi/world.rs` | duplication | three times bytes to lower case hex | fixed: `bridge/src/hex.rs`, with tests |
| F3 | `bridge/src/wifi/net.rs` | other | after a retransmission timeout `snd_nxt` goes back; looked as if a late ACK is ignored | kept: `poll` sends everything up to the window again in the same call, so a late ACK counts. By reading, no test |
| F4 | `bridge/src/wifi/net.rs` | bug? | a TCP flow whose firmware side went away has no limit: repeated and polled until the end of the run. Not reproduced | to check |
| F5 | `bridge/src/wifi/world.rs` | bug | station plus own access point on another channel: join always fails (reason 2). Shown with a scratch test; same channel works | new ticket 066 |
| F6 | `bridge/src/wifi/world.rs` | dead code | `Link::wpa2` only read by `let _ = link.wpa2;` | fixed: removed |
| F7 | `bridge/src/wifi/world.rs` | other | no retune after a beacon timeout; own access point still found with both on one channel (scratch test) | kept, belongs to 066 |

## Decisions and assumptions

- 2026-12-19: 060 merged during this ticket; `bridge/src/upload/port.rs` is free again (R5).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --lib` | 107 passed, 0 failed, 3 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | ok |

## Test changes

None.

## Open problems

None.
