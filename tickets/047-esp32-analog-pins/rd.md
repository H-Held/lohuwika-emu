# 047 - ADC, DAC and touch pins on ESP32 and ESP32-S3

- Status: in-progress
- Difficulty: expert (ADC model with attenuation, DAC, touch; protocol `adc` mode)
- Task: none
- Requested by: Lucas (found by emu#045)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/047-esp32-analog-pins
- Merge into: dev
- Needs: none
- Related: 045
- Decision: none
- Version impact: Y

## Goal

The chip has ADC1/ADC2 (ESP32 18 channels, S3 20), DAC (ESP32 GPIO25, GPIO26) and touch. The target offers no `adc` mode. Also: ADC2 not usable with Wi-Fi on (ESP32), overvoltage clamps (LoHuWiKa#135).

## Requirements

- R1: The ignored test `adc_channels_offer_adc` in `bridge/src/qemu_reference.rs` passes without `#[ignore]`; the matching `gap_047_*` test of today's behaviour is removed in the same commit (TC entry).

## Out of scope

- Other gaps of 045.
