# 074 - Summary

- Result: the static DAC voltage of ESP32 GPIO25 and GPIO26 reaches the engine as `analog`. `edge` on a pin with mode `touch` sets the
  touch count that the firmware of `esp32` and `esp32s3` reads. See [dac-touch.md](../../../docs/dac-touch.md).
- Needs a new QEMU build (`sh scripts/build-qemu.sh`, patch `0030`) and new matrix images.
- Merged into: dev. Version impact: Y.
- Last complete `PROGRESS.md`: commit `f422bea6`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-31 | raw touch counts are fixed: ESP32 1000 and 400, ESP32-S3 30000 and 45000 | the protocol gives only touched or released; the numbers are chosen, not measured |
| 2026-12-31 | modes and capabilities `dac`, `touch` in the endpoint `hello` only when the engine offers them | an older engine refuses unknown mode names |
| 2026-12-31 | new C ABI functions, ABI number stays 1 | nothing existing changed, as for inputs and ADC before |
| 2026-12-31 | cosine generator and DMA output of the DAC: `EMU017`; no touch interrupts | not asked by the ticket |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `f422bea6` (Linux, local, QEMU built from the patches) | 840 passed, 0 failed, 8 ignored |
| CI 52914592531 at `f422bea6` | Linux, Windows, macOS, emulators (with esp32-demo of LoHuWiKa dev), cargo deny: success; package jobs skipped |
| C1 matrix cells `dac` (code 128, 255) | pass: 3.3 V * 128 / 255 between command and answer |
| C2 the same cells with `off`, `the_esp32s3_has_no_dac`, `a_reset_by_en_switches_the_dac_off` | pass |
| C3 matrix cells `touch` on every touch pin of both chips | pass |
| C4 the same cells before any `edge`, `a_pad_without_the_mode_touch_reads_untouched` | pass, no hang |

## Test changes

TC-074-1 (15 messages, new mode names), TC-074-2 (matrix cells `dac` and `touch` run), see
[TEST_CHANGES.md](../../../docs/TEST_CHANGES.md).

## Open points

- Not modelled: touch interrupts and wake-up, denoise, proximity, waterproof, timeout, filter, adapting benchmark.
- Not compared with a real board.
