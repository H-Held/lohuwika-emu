# 097 - ESP32, ESP32-S3: I2C write after an address NACK without ack check, and two more I2C model edge cases

- Status: in-progress
- Difficulty: medium (QEMU I2C model, test firmware)
- Task: none
- Requested by: cleanup emu#096 (review of emu#088, 2026-12-25)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/097-esp32-i2c-nack-without-ack-check
- Merge into: dev
- Needs: none
- Related: 088, 096
- Decision: none
- Version impact: Z

## Goal

Two edge cases of the I2C master model of emu#088
(`qemu/patches/0027-esp32-i2c-pins.patch`, `hw/i2c/esp32_i2c.c`) give a
wrong bus or wrong lines.

1. A `WRITE` command with ack check off (`ACK_CHECK_EN` 0): the address
   byte gets a NACK. The model sets `trans_ongoing` back to false, so the
   next byte of the same `WRITE` goes to `i2c_start_transfer` as a new
   address. A data byte 0x90 or 0x91 then addresses the `tmp105` at 0x48 on
   the ESP32. On the chip the master sends the rest as data bytes on the
   wire; no device takes them.
2. `esp32_i2c_last` on an empty wire appends a step with SCL 1 and SDA 1,
   not the current levels `s->scl`, `s->sda`. A command list that goes on
   after an `END` (lines held) and whose first command adds no step (`END`
   alone, `WRITE` with `BYTE_NUM` 0) then shows both lines released at once.
3. `esp32_i2c_timing` cuts every hold and setup register of the ESP32 with
   the mask 0x3ff. `I2C_SCL_STOP_HOLD_TIME` has 14 bits on the ESP32
   (`I2C_SCL_STOP_HOLD_TIME_V` 0x3FFF in ESP-IDF v6.1.1 `i2c_reg.h`), so a
   stop hold over 1023 cycles of 80 MHz (bus slower than about 40 kHz) is
   too short.

## Requirements

- R1: After an address NACK with ack check off, the other bytes of the
  `WRITE` go out on the pins as data bytes. No bus device sees a start or
  a byte of them.
- R2: With ack check on, the behaviour stays as today (`ACK_ERR`, stop).
- R3: A command that adds no line change after an `END` keeps SCL and SDA
  at their levels; no edge on the pins.
- R4: On the ESP32 the stop hold time uses all 14 bits of
  `I2C_SCL_STOP_HOLD_TIME`; the other ESP32 fields keep 10 bits, the
  ESP32-S3 fields 9 bits.

## Edge cases and errors

- `WRITE` with `BYTE_NUM` 1 (address only): unchanged.
- Read after the NACK in the same command list.

## Affected areas

- `qemu/patches/` (a new patch on top of 0027, or 0027 changed),
  `examples/components/lohuwika_matrix/` or a test firmware, `cli/tests/esp32/`.

## Out of scope

- Clock stretching, device models on the host side (emu#088 open points).

## Decisions and assumptions

- 2026-12-25: found in cleanup emu#096 by reading the patch (findings Q3,
  Q4, Q5 in `docs/reviews/2026-12-25-096-cleanup.md`). Upstream
  `esp32_i2c.c` ended the `WRITE` at the NACK; it never sent the rest to
  the bus as an address either.
