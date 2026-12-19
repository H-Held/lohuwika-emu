# 060 - Upload: bytes sent again after a rollback keep 115200 baud

- Status: in-progress
- Difficulty: easy (keep the baud per sent byte, tests)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 057)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/060-upload-resend-baud
- Merge into: dev
- Needs: none
- Related: 057 (finding F5), 023
- Decision: none
- Version impact: Z

## Goal

`UsbUart` (`bridge/src/upload/port.rs`) remembers the host bytes it gave to
UART0 RX in `sent` as `(time, byte)`. `discard_inputs_after` drops them in
the emulator and sends them again, each with `baud: 115_200`. After
`CHANGE_BAUDRATE` (`lohuwika-emu upload --baud` other than 115200) the host
sends at the new baud, so bytes sent again get a frame time 8 times too
long (921600) and overlap; the chip gets them later or garbled than without
the rollback. Found by review; not reproduced yet.

## Requirements

- R1: A byte sent again after `discard_inputs_after` has the same time,
  baud and format as when it was first sent.
- R2: An upload at 921600 baud with a rollback in the middle of
  `FLASH_DEFL_DATA` ends with `done` and the same flash content as without
  the rollback.

## Edge cases and errors

- Rollback before the baud change: 115200 as today.
- Rollback that cuts a byte (start before, end after the rollback time):
  decide and record (assumed: sent again whole, same start time).

## Affected areas

- `bridge/src/upload/port.rs`, tests next to it or `cli/tests/esp32/upload.rs`.

## Out of scope

- Host state machine (`upload/mod.rs`), port protocol, error texts.

## Decisions and assumptions

- 2026-12-14: found by review (057). Negative test first: show the wrong
  baud on base.
