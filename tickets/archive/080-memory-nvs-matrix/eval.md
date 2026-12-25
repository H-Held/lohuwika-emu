# 080 - Memory limits and NVS retention - Eval

## Setup

Linux, as job `emulators`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test --release -p lohuwika-emu --test esp32 memory_matrix::boundaries` | all modules pass |
| C2 | R1 | negative | `... boundaries_detect_wrong_pattern` | flipped byte in host check fails with module, region, address |
| C3 | R2 | positive | `... heap_limit` | every module: total inside the bounds of R2, `malloc(largest)` succeeds, `malloc(total + 1)` is `NULL` |
| C4 | R2 | negative | temp matrix: SRAM halved; second copy: PSRAM size of one module doubled (`esp32-s3`) | both fail naming module, measured and matrix size |
| C5 | R3 | positive | `... nvs_survives_reset` | value equal after reset and across sector |
| C6 | R3 | negative | `... nvs_detects_lost_key` (erase partition between runs) | read reports `ESP_ERR_NVS_NOT_FOUND`, test expects exactly that |
| C7 | R4 | positive | `... nvs_full` | `ESP_ERR_NVS_NOT_ENOUGH_SPACE`, old keys equal |
| C8 | R4 | negative | same | no crash, no silently lost old key |
| C9 | R5 | positive | two runs same seed | same sequence, pass |
| C10 | R5 | negative | different seed | different sequence, pass |
| C11 | edge | negative | module without PSRAM | PSRAM counted "not present", not "pass" |
| C12 | R6 | positive | release, median of 3 per test | each test in module of its class (`speed_medium` ≤ 60 s, else `speed_slow`) |
| C13 | R6 | negative | same | no test > 2 s outside `speed_medium`/`speed_slow` |

## Required tests

- `cargo test --release -p lohuwika-emu --test esp32 -- speed_medium speed_slow` and all fast tests.

## Done when

- All checks pass.
