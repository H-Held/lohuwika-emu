# 063: change two times in the recorded ESP32-S3 power trace?

- Ticket: 063
- Asked: 2026-12-19, dennisclaude1
- Status: closed

## Question

May 063 change two times in the golden file
`cli/tests/traces/esp32s3_power.power`? A wait of 10 ms in the boot took only
9.07 ms, because QEMU counted the slow clock 10 % too fast.

## Options

| Option | Consequences |
|---|---|
| A: `22825420000` to `23753392000`, `39026564000` to `39954560000` | Boot wait is 10 ms, timer sleeps have the set length. States, clocks and their order stay |
| B: no change | 063 cannot merge: every timer sleep would be about 10 % short |

## Recommendation

A. With 053 and 052 the times are measured again after each merge.

## Blocked

Merge of 063.

## Can continue

Everything else. Proof: `PROGRESS.md` on `ticket/063-esp32s3-light-sleep`.

## Answer

Henry, 2026-12-21 (chat with his AI): A. Times measured again after the merges of 053 and 052.
