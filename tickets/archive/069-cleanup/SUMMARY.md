# 069 - Summary

- Result: review of 067, 066, 062, 012, 010: 14 findings, 7 fixed, 7 kept with
  reason, no bug. Report:
  [2026-12-19-069-cleanup](../../../docs/reviews/2026-12-19-069-cleanup.md).
- Merged into: dev
- Version impact: none
- Last complete progress: commit `cdadade`, `tickets/069-cleanup/PROGRESS.md`

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `bridge/src/qemu.rs`, `bridge/src/target.rs` | duplication | text "cannot be read" of `EMU018` built twice (062) | fixed: `qemu::unreadable` |
| F2 | `bridge/src/protocol/endpoint.rs` | other | doc line of `close` stands at `stopper` | fixed |
| F3 | `bridge/src/trace.rs` | unclear structure | `connection_error` mixes `then_some`, `filter` and `?` (012) | fixed: early return |
| F4 | `cli/tests/avr.rs` | duplication | `serve` and `serve_power` differ only in the capabilities | fixed: `serve_with`, asserts unchanged |
| F5 | `cli/tests/avr/trace.rs` | unclear structure | `example` names every example twice (012) | fixed |
| F6 | `bridge/README.md` | other | says 13 messages, there are 14 since 028 | fixed |
| F7 | `cli/tests/trace.rs` | missing test | replay of a trace that starts with an answer (012) | fixed: new test |
| F8 | `bridge/src/trace.rs`, `bridge/src/protocol/message.rs` | duplication | own small field readers next to `Obj` | kept: `Obj` gives protocol errors, the trace needs `EMU032` |
| F9 | `bridge/src/trace.rs` | other | every sent message is encoded twice with `--trace` (for `bytes`) | kept: only with `--trace`, simple |
| F10 | `cli/src/commands.rs`, `bridge/src/wifi/world.rs` | unclear structure | large files (about 900 and 2200 lines) | kept: a split moves much code and hides history; no unclear part found |
| F11 | `cli/tests/*.rs`, `cli/tests/esp32/*.rs` | duplication | `serve`, `close`, `edges`, `text` per target | kept: they differ in options, pins and asserts |
| F12 | `bridge/src/wifi/net.rs`, `world.rs`, `frame.rs`, `bridge/tests/wifi.rs` | other | 066, 067 read again: nothing found | kept |
| F13 | `bridge/src/session.rs`, `protocol/error.rs`, `protocol/message.rs`, `bridge/src/error.rs`, `bridge/src/lib.rs`, `bridge/tests/endpoint_error.rs`, `bridge/tests/protocol.rs`, `bridge/tests/client/mod.rs` | other | 010 read again: nothing found | kept |
| F14 | `cli/tests/cli.rs`, `esp32.rs`, `esp32/*.rs`, `rtl.rs`, `stm32.rs`, `traces/` | other | test changes of 010, 012, 062 read again: nothing found | kept |

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | No benchmark | only error paths, comments and tests changed |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (all time classes, all emulators) on `cdadade` | 559 passed, 0 failed, 11 ignored (known gaps) |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

- None. One new test (F7); no test merged or removed, no expectation changed.

## Not verified, open points

- Windows, macOS and WSL not run here.
- Not reviewed: files of locked ticket 018 (`scripts/`, `THIRD_PARTY.md`,
  packaging docs); no ticket of this round changed `scripts/`.
