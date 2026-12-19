# 065 - Progress

Updated: 2026-12-19 12:15 UTC

## State

Review running. Base: `7a3d6b0`. No code change yet.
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
| F2 | `bridge/src/qemu.rs`, `upload/md5.rs`, `wifi/world.rs` | duplication | three times bytes to lower case hex | open |
| F3 | `bridge/src/wifi/net.rs` | bug? | after a retransmission timeout `snd_nxt` goes back; a late ACK of data sent before then lies past `in_flight` and is ignored. Not reproduced | to check |
| F4 | `bridge/src/wifi/net.rs` | bug? | a TCP flow whose firmware side went away has no limit: repeated and polled until the end of the run. Not reproduced | to check |

## Decisions and assumptions

- 2026-12-19: 060 (`bridge/src/upload/port.rs`) is locked: file not touched here (R5).

## Tests

None yet.

## Test changes

None.

## Open problems

None.
