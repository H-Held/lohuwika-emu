# 079 - Run every pin function of the matrix - Eval

## Setup

Linux, as job `emulators` in `.github/workflows/rust.yml` (QEMU and ESP-IDF via `scripts/fetch-esp32.sh`).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | build firmware with the script for both chips | both ELF files exist |
| C2 | R1, edge | negative | host sends function not in matrix | answer `err not-allowed`, pin level unchanged |
| C3 | R2 | positive | `cargo test --release -p lohuwika-emu --test esp32 matrix` | all non-ignored cells pass |
| C4 | R2 | negative | test with firmware build flag that inverts output level (temp) | cells fail with chip, pin, function |
| C5 | R3 | positive | same run output | `matrix: esp32: <n> cells` and `esp32s3`, n = matrix cell count = m + i + k |
| C6 | R3 | negative | temp copy of matrix with one extra cell | run reports n+1 cells (cell not skipped) |
| C7 | R4 | positive | run twice with `LOHUWIKA_EMU_MATRIX_SEED=7` | same sequence, seed printed |
| C8 | R4 | negative | different seed | different sequence, still all pass |
| C9 | R5 | positive | list `#[ignore` in `matrix.rs` | each names `gap emu#NNN`, ticket exists |
| C10 | R5 | negative | sum of run, ignored and not-run cells; list the not-run cells | = matrix cell count; not-run holds only DAC, touch (`emu#074`) and strapping (`emu#048`) |
| C11 | R6 | positive | CI job `emulators` | runs `matrix` tests |
| C13 | R6 | negative | grep `.github/workflows/rust.yml` | no `--skip` that excludes `matrix` in job `emulators` |
| C12 | edge | negative | command for GPIO 20 on `esp32` | `err no-pin` |

## Required tests

- `cargo test --release -p lohuwika-emu --test esp32 -- speed_medium speed_slow` and all fast tests.

## Done when

- All checks pass.
