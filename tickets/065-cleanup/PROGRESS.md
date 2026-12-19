# 065 - Progress

Updated: 2026-12-19 12:55 UTC

## State

Review and refactor done. Base: `7a3d6b0`.

## Next step

Benchmark, full test run (all time classes, all emulators), report
`docs/reviews/`, SUMMARY, merge.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `bridge/src/qemu.rs` | other | `Chip::strapping` is only read by tests (`allow(dead_code)` outside tests) | kept: `qemu_reference.rs` checks the chip data against the reference with it |
| F2 | `bridge/src/qemu.rs`, `upload/md5.rs`, `wifi/world.rs` | duplication | three times bytes to lower case hex | fixed: `bridge/src/hex.rs`, with tests |
| F3 | `bridge/src/wifi/net.rs` | other | after a retransmission timeout `snd_nxt` goes back; looked as if a late ACK is ignored | kept: `poll` sends everything up to the window again in the same call, so a late ACK counts. By reading, no test |
| F4 | `bridge/src/wifi/net.rs` | bug | a TCP flow whose firmware side went silent has no limit: 18000 repeats in one simulated hour, flow stays open. Shown with a scratch test | new ticket 067 |
| F5 | `bridge/src/wifi/world.rs` | bug | station plus own access point on another channel: join always fails (reason 2). Shown with a scratch test; same channel works | new ticket 066 |
| F6 | `bridge/src/wifi/world.rs` | dead code | `Link::wpa2` only read by `let _ = link.wpa2;` | fixed: removed |
| F7 | `bridge/src/wifi/world.rs` | other | no retune after a beacon timeout; own access point still found with both on one channel (scratch test) | kept, belongs to 066 |
| F8 | `bridge/src/mem/mod.rs`, `bridge/src/radio/medium.rs` | duplication | two equal `json_string` (057 F9) | fixed: `bridge/src/json.rs`, with test |
| F9 | `bridge/src/protocol/item.rs` | duplication | `write_json_string` is nearly the same as `json_string` | kept: writes `\n`, `\r`, `\t` short; one function would change output |
| F10 | `bridge/src/mem/mod.rs` | naming | `beside()` only wraps `with_extension`, comment wrong (057 F10) | fixed: removed, `with_extension` called directly |
| F11 | `bridge/src/qemu.rs`, `bridge/src/renode.rs` | duplication | two equal `frame_bits` (057 F13) | fixed: one in `bridge/src/line_child.rs` |
| F12 | `bridge/src/simavr.rs` | duplication | `bits_per_frame`: third, strict count (057 F13) | kept: refuses bad formats, the other does not; joining changes behaviour |
| F13 | `bridge/src/mem/mod.rs`, `cli/src/commands.rs` | duplication | PSRAM text built twice (057 F11) | kept: texts differ (`no PSRAM`, `none`) |
| F14 | `bridge/tests/input_only.rs` | duplication | fake endpoint builds `PinInfo` by hand (057 F16) | kept: short, independent of the code under test |
| F15 | `scripts/fetch-verilator.sh` | bug | build fails with flex 2.7.20: `yyread()` defined twice | new ticket 068 |
| F16 | `cli/tests/esp32/validation_runtime.rs` | other | ignore text of `gap_wifi_start_returns_ok` says "no Wi-Fi model on dev"; 025 is merged. Run with `--ignored`: the gap is still real (ESP-IDF's own driver, without the shim, asserts) | kept: only the text is old; `docs/` with the same text is 018 area |

## Decisions and assumptions

- 2026-12-19: 060 merged during this ticket; `bridge/src/upload/port.rs` is free again (R5).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --lib` | 107 passed, 0 failed, 3 ignored |
| `cargo test --release --locked -p lohuwika-emu-bridge` after F8 to F11 | 291 passed, 0 failed, 3 ignored |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | ok |

## Test changes

None.

## Open problems

None.
