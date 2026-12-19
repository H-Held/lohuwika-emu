# 012 - Summary

- Result: `serve --trace` records every protocol message as a JSON line,
  `replay` sends a trace again and compares every answer, `trace stats` counts
  it. Four AVR example sessions are recorded and replayed as tests.
- Merged into: dev
- Version impact: Y
- Last complete progress: commit `b02504b`, `tickets/012-protocol-trace/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | New code `EMU034` for a replay difference | the ticket names the text, not a code; `EMU030` to `EMU032` mean other things |
| 2026-12-19 | `software` in the endpoint `hello` is not compared | else every release breaks every recorded trace |
| 2026-12-19 | Timeout, broken frame and lost connection at the end of a trace give a `note:`, no difference | they come from the connection, a replay has none |
| 2026-12-19 | `msg` is JSON also in a CBOR session; `bytes` is the wire size | one readable format |
| 2026-12-19 | A trace write error during the session ends it with `EMU030` | no silent run without trace |
| 2026-12-19 | A cut trace is refused by `replay` (`EMU032`) | its messages are incomplete |
| 2026-12-19 | `replay` has no `--serial` | serial traffic is not in the trace |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (all time classes, all emulators) on `b02504b` | 552 passed, 0 failed, 11 ignored (known gaps) |
| `cli/tests/trace.rs` (scripted; C2, C3, C5, C6, C9 to C11) | 14 passed, 0 failed |
| `cli/tests/avr/trace.rs` (simavr; C1, C2, C4 to C8, R6) | 4 passed, 0 failed |
| C9 by hand: folder with mode 555 | exit 1, `EMU030`, no `listening on` line |
| C10 by hand: AVR trace on `scripted` | exit 1, `EMU031` |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

- TC-012-1: `help_shows_every_command`: help names the new commands. See
  `docs/TEST_CHANGES.md`.

## Not verified, open points

- Windows, macOS and WSL not run here. The new simavr tests are Linux only
  (TC-005-2), `cli/tests/trace.rs` runs on every OS in CI.
- Only atmega328p and scripted traces were replayed, no ESP32, STM32 or RTL
  trace.
