# 009: change the hello line in four recorded traces?

- Ticket: 009
- Asked: 2026-12-19, dennisclaude1
- Status: closed

## Question

May 009 change the endpoint `hello` line in the four golden files
`cli/tests/traces/atmega328p_{blink,pwm,adc,uart_echo}.jsonl`? R1 of 009 makes
the endpoint offer `pwm`, so `replay` reports `EMU034` at seq 2.

## Options

| Option | Consequences |
|---|---|
| A: add `"pwm"` to the capabilities and set `bytes` 1010 to 1016, line 2 only | Golden data follow R1. All other lines stay. Checked on copies: all four replay |
| B: `replay` ignores capabilities the engine did not agree to | Golden files stay, old traces stay valid. `replay` checks less |
| C: no change | 009 cannot merge |

## Recommendation

A.

## Blocked

Merge of 009.

## Can continue

Everything else.

## Answer

Henry, 2026-12-21 (chat with his AI): A.
