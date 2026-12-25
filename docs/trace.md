# Protocol trace

Record what engine and endpoint said, read it, replay it as a test (emu#012).
Commands: [cli/README.md](../cli/README.md#trace-and-replay).

## Format

JSON lines, UTF-8, one line per message, in the order the endpoint handled
them:

```json
{"seq":4,"dir":"in","sim_t_ps":0,"bytes":35,"msg":{"type":"advance","until":1200000}}
```

| Field | Meaning |
|---|---|
| `seq` | 1, 2, 3, ... without gaps |
| `dir` | `in` from the engine, `out` to the engine |
| `sim_t_ps` | accepted time `t_acc` in ps: `in` before, `out` after the message was handled |
| `bytes` | bytes on the wire with the frame (CBOR: 4 length bytes, JSON: line end) |
| `wall_ms` | only with `--trace-wall`: ms since the trace was opened |
| `truncated` | only `true`, only for a message longer than `--trace-max-msg-bytes` |
| `type` | only with `truncated`: message type |
| `msg` | the message as JSON, also in a CBOR session; with `truncated` its first bytes as a string |

- A frame that holds no data item (broken JSON or CBOR, too long) is not a
  message and is not in the trace. The `bye` that answers it is.
- A trace holds all data of the session, also `uart` bytes. Look into it
  before you share it.

## Replay

`replay` starts the target, sends every `in` message and compares every `out`
message with the trace. Not compared:

- `software` in the `hello` of the endpoint: a trace stays valid for the next
  version.
- An error that comes from the connection (`P0006`, or `P0004` and `P0005` for
  a broken frame) and answers that are missing because the connection was lost.
  Only at the end of a trace; a `note:` line names them.

An emulator error is an answer like any other (`bye` `P0014`, example
`EMU012`): the same error replays, a new or missing one is `EMU034`.

## Recorded examples

`cli/tests/traces/atmega328p_{blink,pwm,adc,uart_echo}.jsonl`, replayed by
`cli/tests/avr/trace.rs`. A new recording is a change of golden data: rules in
[WORKFLOW.md](WORKFLOW.md#test-manipulation-is-forbidden).
