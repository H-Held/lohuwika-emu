# 074 - Progress

Updated: 2026-12-31 06:25 UTC

## State

Bridge, C core, QEMU models (patch 0030), matrix firmware, tests and docs are written. Bridge tests and the matrix tests of both chips pass
with the locally built QEMU.

## Next step

Build QEMU from the patches again (`scripts/build-qemu.sh`), full run, CI, merge.

## Decisions and assumptions

- 2026-12-31: raw touch counts are fixed values (ESP32 1000 and 400, ESP32-S3 30000 and 45000). The protocol gives only touched or released.
- 2026-12-31: modes and capabilities `dac` and `touch` are in the endpoint `hello` only when the engine offers them. An older engine refuses
  unknown mode names.
- 2026-12-31: new functions of the C ABI without a new ABI number, like the inputs and the ADC before.
- 2026-12-31: cosine generator and DMA output of the DAC give `EMU017`; no touch interrupts. Neither is asked by the ticket.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix` | 45 passed, 0 failed (before the last checks of the firmware) |
| same, only the matrix and DAC/touch tests, final firmware | 23 passed, 0 failed |

## Test changes

- TC-074-1: `bridge/tests/protocol.rs`, 15 messages and the new mode names (LoHuWiKa#243).
- TC-074-2: `cli/tests/esp32/matrix.rs`, the cells `dac` and `touch` run.
