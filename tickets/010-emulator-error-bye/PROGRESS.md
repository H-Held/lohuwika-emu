# 010 - Progress

Codes that end a session after `hello` on `dev` at the start of this ticket
(R1). All pass `Failure::Adapter` or the trace in `session.rs`, one place:

- `EMU003`, `EMU010` (during the run), `EMU012`, `EMU015`, `EMU026`, `EMU030`
  (trace), `EMU046`, `EMU050`.
- `EMU011`, `EMU016` come from the same line protocol, normally before
  `hello`; after it they take the same way.
- Not sent: `EMU027` (the client is gone).

State 2026-12-19: code, docs and tests done; new tests failed on the old code
(4 in `endpoint_error.rs`, 2 in `protocol.rs`, AVR, RTL, trace). Next: full
test run, SUMMARY, merge.
