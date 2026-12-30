# 094: accept the test changes of the ESP32-S3 clock fix?

- Ticket: 094
- Asked: 2026-12-25, dennisclaude1
- Status: closed

## Question

May 094 change four times in the golden file
`cli/tests/traces/esp32s3_power.power` and let the Wi-Fi sleep test accept
two lines of two tasks in either order? Both follow from the fix: the clock
registers now read what the firmware wrote, so ESP-IDF calibrates the BBPLL
when it leaves the crystal, as on the chip.

## Why it matters

Without the fix the firmware runs at 80 MHz after every light sleep instead
of its clock (160 MHz by default). Details, measured values and reasons:
`PROGRESS.md` on `ticket/094-esp32s3-clock-after-light-sleep`.

## Options

| Option | Consequences |
|---|---|
| A: messages 2 to 5 to `31136452000`, `31889172000`, `41914800000`, `50040280000`; `SLEEP_RUN` accepts "woke 4" and "wifi: disconnected 200" after the 7 s sleep in either order | The boot is 30 to 56 us longer (BBPLL calibration). States, clocks and their order stay. The firmware keeps its clock after a light sleep. Every other line of `SLEEP_RUN` stays in order |
| B: no change | 094 cannot merge. The firmware runs at 80 MHz after a light sleep |

## Recommendation

A. The new times come from code that also runs on the chip. The two Wi-Fi
lines come from two FreeRTOS tasks without synchronisation; their order
changed with about 0.1 ms between them, so a fixed order makes the test
flaky.

## Blocked

Merge of 094.

## Can continue

Everything else. The fix and its test are on the ticket branch.

## Answer

Henry, 2026-12-30 (chat with his AI): A. Check the four times again after `dev` is merged into the ticket branch.
