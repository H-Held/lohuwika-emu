# 010 - Summary

- Result: an emulator error after the client connected reaches the engine as
  `bye` `P0014` `endpoint error: <EMU code>: <message>`, then the connection
  closes. Stderr and exit code unchanged.
- Merged into: dev
- Version impact: Y
- Last complete progress: commit `535ad2d`, `tickets/010-emulator-error-bye/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | One place in `session.rs` for all codes: `EMU003`, `EMU010`, `EMU012`, `EMU015`, `EMU026`, `EMU030`, `EMU046`, `EMU050` | R1 asks for every code that ends a session |
| 2026-12-19 | `EMU030` (trace) is sent too, also when the engine `hello` cannot be recorded | it ends a session; DRAFT.md 9.13 allows `P0014` in every state |
| 2026-12-19 | Message cut to 1024 bytes of `text` | limit of `bye`; stderr keeps the whole text |
| 2026-12-19 | `replay` compares the `P0014` `bye` like any answer | before, a recorded emulator error could not replay |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (all time classes, all emulators) on `535ad2d` | 558 passed, 0 failed, 11 ignored (known gaps) |
| `bridge/tests/endpoint_error.rs` on the old code | 2 passed, 4 failed |
| same, with the change (C2, C5, length limit, trace) | 6 passed, 0 failed |
| C1, C3 `avr.rs`, C6 `stm32.rs`: `adc_channel_without_node_stops_with_emu012` | passed |
| C7 `rtl.rs`: `finish_ends_the_run_with_emu026` | passed |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

- TC-010-1: 9 tests expect the reason instead of a close without a message.
- TC-010-2: unknown `bye` code: text names `P0014`. See
  `docs/TEST_CHANGES.md`.

## Not verified, open points

- Windows, macOS and WSL not run here.
- A LoHuWiKa engine that does not know `P0014` rejects it as unknown code
  (DRAFT.md section 13).
