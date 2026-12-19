# 065 - Summary

- Result: done. Review of 020, 025, 028, 046, 055, 059, 061: 16 findings. 5
  fixed (F2, F6, F8, F10, F11), 3 bugs as new tickets 066 to 068 (F5, F4,
  F15), 8 kept with reason. No behaviour change, no test merged or removed.
- Merged into: `dev`
- Version impact: none (CHANGELOG entry marked `(Z)`, the format needs one)
- Report: [docs/reviews/2026-12-19-065-cleanup.md](../../../docs/reviews/2026-12-19-065-cleanup.md)
  (method, changes, benchmark, skipped files).
- Base: `dev` `7a3d6b0`.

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

Fixed in `1eae8d2` (F2), `eef6e9d` (F6), `52a6f55` (F8, F10, F11).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | `write_json_string` (protocol) not joined with `json_string` | it writes line breaks in another form: output would change |
| 2026-12-19 | Review report and CHANGELOG entry although `docs/` and `CHANGELOG.md` are 018 area | as in 057: new file and one entry |
| 2026-12-19 | Verilator for the test run built with a corrected copy of `fetch-verilator.sh` outside the repository | the script fails here (F15) and `scripts/` is 018 area; same pinned archive |

## Eval checks

| # | Result |
|---|---|
| C1 | pass: findings table above |
| C2 | pass: every changed code file belongs to F2, F6, F8, F10 or F11 (`bridge/src/upload/port.rs`, `tests.rs` came from `dev` with 060) |
| C3 | pass: see Tests |
| C4 | pass: negative tests of the reviewed tickets are part of the full run, unchanged |
| C5 | pass: moved code is the same; bugs link 066 to 068 |
| C6 | pass: no test merged or removed |
| C7 | pass: no expected value, tolerance, skip or golden file changed |
| C8 | pass: no file of 018 except the new report and one CHANGELOG entry |

## Tests

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | pass |
| `cargo test --workspace --release --locked --no-fail-fast` on `ff12d6f` (all time classes; QEMU, Renode, simavr, Verilator built locally) | 520 passed, 0 failed, 11 ignored (known gaps) |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` on the merged state (only report, CHANGELOG and `tickets/` differ) | 370 passed, 0 failed, 3 ignored |

## Test changes

None. New unit tests in `hex.rs` and `json.rs`.

## Not verified, open points

- Test files were searched for duplicate helpers, not read in full.
- Windows and macOS not run.
- Skipped files for the next cleanup: see the report.
