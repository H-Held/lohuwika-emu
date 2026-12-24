# 053: change five times in the recorded ESP32-S3 power trace?

- Ticket: 053, 052
- Asked: 2026-12-19, dennisclaude1
- Status: closed

## Question

May 053 and 052 change five times in the golden file
`cli/tests/traces/esp32s3_power.power`? 053: the cycle counter runs at the CPU
clock, the firmware starts about 10 ms earlier. 052: the ROM log takes its
line time, the firmware starts about 19 ms later.

## Options

| Option | Consequences |
|---|---|
| A: new times for the five boot messages, run end moved by the same shift (053 alone: 45 ms instead of 55 ms) | Golden data follow R1 of both tickets. States, clocks and their order stay. 053 checked on a copy: the test passes |
| B: no change | 053 and 052 cannot merge: cycle counter stays at 40 MHz, firmware with the ESP-IDF log level INFO does not boot |

## Recommendation

A.

## Blocked

Merge of 053 and 052.

## Can continue

Everything else.

## Answer

Henry, 2026-12-21 (chat with his AI): A. Applies to 053 and 052. Times measured again after each merge (053, 052, 063 touch the same file).
