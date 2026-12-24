# 056: closer instruction timing, or only documented error bounds?

- Ticket: 056
- Asked: 2026-12-20, dennisclaude1
- Status: closed

## Question

Shall ESP32 and ESP32-S3 get another time per instruction than 4 ns, although
this moves the times in the golden file `cli/tests/traces/esp32s3_power.power`?

## Options

| Option | Consequences |
|---|---|
| A: document the error bounds only | No golden data change. R1 of 056 changes: the gap test stays ignored. Loops still run faster than on the chip |
| B: one other fixed time per instruction (1 cycle at 240 MHz: 4.17 ns) | R1 can pass, the timing is still not cycle accurate (branches, FPU, memory). New golden times, own QEMU patch, because `-icount shift` knows only powers of 2 |
| C: costs per kind of instruction | Closest to the chip. Large QEMU patch, new golden times, slower runs expected (not measured) |

## Recommendation

A. B moves all times by about 4 % and stays wrong where loops and memory count.

## Blocked

056. It also needs 053: the cycle counter of the ESP32-S3 runs at 40 MHz until then.

## Can continue

Everything else.

## Answer

Henry, 2026-12-21 (chat with his AI): A. R1 of 056 changes to documented error bounds; the gap test stays ignored.
