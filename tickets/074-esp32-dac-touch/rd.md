# 074 - ESP32, ESP32-S3: DAC outputs and touch pins

- Status: blocked
- Difficulty: expert (protocol message first, then two device models)
- Task: none
- Requested by: emu#047
- Locked by: none
- Base: dev
- Branch: ticket/074-esp32-dac-touch
- Merge into: dev
- Needs: a LoHuWiKa protocol message for analog outputs and for touch (`docs/protocol/DRAFT.md`: "Analog outputs (DAC): no message yet")
- Related: 047, 045
- Decision: none
- Version impact: Y

## Goal

ESP32: DAC on GPIO25 and GPIO26. Both chips: capacitive touch. emu#047 brought
only the ADC. Firmware that uses DAC or touch gets no error and no effect.

## Requirements

- R1: The DAC voltage of GPIO25 and GPIO26 reaches the engine.
- R2: Touch channels give a value the engine or the test sets.
- R3: Until then, documented as a gap (`docs/esp32-validation.md`, done in 047).

## Out of scope

- The protocol message itself (LoHuWiKa).
