# 053: change five times in the recorded ESP32-S3 power trace?

- Ticket: 053
- Asked: 2026-12-19, dennisclaude1
- Status: open

## Question

May 053 change five times in the golden file
`cli/tests/traces/esp32s3_power.power`? The cycle counter now runs at the CPU
clock, so waits in the bootloader have their real length and the firmware
starts about 10 ms earlier.

## Options

| Option | Consequences |
|---|---|
| A: new times for the five boot messages, run end 45 ms instead of 55 ms | Golden data follow R1. States, clocks and their order stay. Checked on a copy: the test passes |
| B: no change | 053 cannot merge, the cycle counter stays at 40 MHz |

## Recommendation

A.

## Blocked

Merge of 053.

## Can continue

Everything else.

## Answer
