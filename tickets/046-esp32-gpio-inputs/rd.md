# 046 - Every GPIO of ESP32 and ESP32-S3 offers mode `in`

- Status: in-progress
- Difficulty: hard (QEMU GPIO input model for GPIO_IN registers)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: DennisPockrandt
- Base: dev
- Branch: ticket/046-esp32-gpio-inputs
- Merge into: dev
- Needs: none
- Related: 045
- Decision: none
- Version impact: Y

## Goal

On the chip every GPIO pad is an input (ESP32 34-39 only inputs). The target offers `in` only on `EN`, strapping and default UART RX pins: firmware that reads buttons or sensors cannot be co-simulated.

## Requirements

- R1: The ignored test `every_gpio_is_an_input` in `bridge/src/qemu_reference.rs` passes without `#[ignore]`; the matching `gap_046_*` test of today's behaviour is removed in the same commit (TC entry).

## Out of scope

- Other gaps of 045.
