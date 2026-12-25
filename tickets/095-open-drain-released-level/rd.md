# 095 - Endpoint reports a released open-drain pin as released, not as a driven 1

- Status: blocked
- Difficulty: medium (protocol, endpoint)
- Task: SIL-00 (protocol, LoHuWiKa)
- Requested by: emu#087 R3 (coordinator of Dennis's AI, 2026-12-25)
- Locked by: none
- Base: dev
- Branch: ticket/095-open-drain-released-level
- Merge into: dev
- Needs: a released (high impedance) level in the LoHuWiKa protocol (`docs/protocol/DRAFT.md`), decided in LoHuWiKa first
- Related: 087, 088
- Decision: none yet (to be asked in LoHuWiKa)
- Version impact: Y

## Goal

Since emu#087, an ESP32 or ESP32-S3 open-drain output 1 releases the line in
QEMU: `GPIO_IN` reads the engine's level. The endpoint still sends `edge`
level 1 for this pin, as if the chip drove it high. The protocol has only
levels 0 and 1. A circuit with another driver or a pull-down on the line
then sees a wrong driven 1.

## Requirements

- R1: When the LoHuWiKa protocol has a released level, the endpoint reports
  a released open-drain pin with it, not with level 1.
- R2: Push-pull outputs and open-drain output 0 are reported as today.
- R3: Without the capability agreed, the behaviour stays as today
  (backward compatible).

## Edge cases and errors

- Switch from open drain to push-pull while the output is 1.
- Peripheral signals with open drain through the GPIO matrix (I2C, emu#088).

## Affected areas

- `bridge/src/qemu.rs`, `bridge/src/protocol/`, QEMU GPIO hook lines.

## Out of scope

- Analog levels of the line.

## Decisions and assumptions

- 2026-12-25: blocked until LoHuWiKa decides the protocol change (AGENTS.md:
  never change the message set here without changing it there first).
