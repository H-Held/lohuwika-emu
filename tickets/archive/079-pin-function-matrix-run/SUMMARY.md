# 079 - Summary

- Result: done. Firmware `examples/<chip>/matrix` (source
  `examples/components/lohuwika_matrix`) and `cli/tests/esp32/matrix.rs` run
  every function of `bridge/data/matrix/<chip>.toml` on every listed pin and
  measure it from outside. `matrix: esp32: 375 cells, 150 pass, 200 ignored,
  25 not run`; `matrix: esp32s3: 545 cells, 290 pass, 225 ignored, 30 not run`.
  Gaps: emu#086 to emu#090. Format and checks: `docs/esp32-matrix-run.md`.
- Merged into: dev
- Version impact: Z (test firmware, tests, docs)
- Last complete progress: commit `a4f35e0`, `tickets/079-pin-function-matrix-run/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | Sessions per chip by pin mode (`out`, `in`, `adc`), console pins in own sessions with UART0 moved (select pin high before the boot) | One mode per pin per session; the console pins must be tested too |
| 2026-12-25 | Command format in `docs/esp32-matrix-run.md`, no `contract.md` | One place that stays after archiving (small deviation) |
| 2026-12-25 | Not run: `dac`, `touch` (emu#074), `strapping` (emu#048) and also `spi-mem`, `psram`, `octal-psram` | Attributes in docs/chip-matrix.md; eval C10 named only the first three (small deviation). `input-only` runs as `err not-allowed` |
| 2026-12-25 | Open-drain checked in `out` (levels) and `in` (released 1 reads the host's 0) | The protocol has no released level; the read-back shows the release (rd.md R2) |
| 2026-12-25 | ESP32 GPIO1, GPIO3: every cell gap emu#090 | UART0 cannot move off them in the emulator |
| 2026-12-25 | All QEMU tests `speed_medium` | Measured: 3 to 20 s each (below) |
| 2026-12-25 | Branch `ticket/079-pin-function-matrix-run` | Name of the lock; rd.md said `ticket/079-pin-function-run` |
| 2026-12-25 | Version impact Z (rd.md: none) | CHANGELOG needs a letter |

## Rejected approaches

- Answers on a second UART for the console pins: needs UART routes too and more pins.
- One session per cell: about 2 s boot each, 900 cells.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `6d05761`, after merging `origin/dev` with 009, 068, 063) | exit 0; summed: 714 passed, 0 failed, 12 ignored (`esp32` `ok. 183 passed; 0 failed; 12 ignored`) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix` | `ok. 13 passed; 0 failed; 9 ignored` |
| same `-- --ignored` | 9 gap tests fail, as expected (C9) |
| Times, release, median of 3 | every cell `esp32` 14.6 s, `esp32s3` 19.6 s; random 6.5 s, 4.8 s; today 2.9 to 4.7 s |
| C4: output level inverted in the firmware (temporary build) | 45 cells fail, e.g. `esp32s3: GPIO0 output: '0 output 0': level 1 after the command, expected 0` |
| C7, C8: `LOHUWIKA_EMU_MATRIX_SEED=7` twice, `8` once | same sequence twice, another for 8; all pass |
| `cargo fmt --check`, clippy `-D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok` |

C1: `downloads/examples/<chip>/matrix.bin` and the ELF in `build-matrix/`.
C2, C12: `edge_cases` in the `out` session of the every-cell tests. C5, C6,
C10: `every_cell_is_counted`, `an_extra_cell_is_not_skipped`. C11, C13: job
`emulators` runs `speed_medium` of `esp32.rs`, no `--skip matrix`.

## Test changes

None.

## Open points

- The 2 s wall limit per cell (rd.md) can fail on a heavily loaded machine
  (seen once with 13 QEMU tests next to other agents' builds; green on rerun).
- `pull-down` passes, but an undriven pad reads 0 in the emulator anyway;
  emu#086 makes the check sharp.
- CI cache key of the ESP32 examples does not hash `examples/components/**`
  (`.github/workflows/rust.yml`, protected): a change of shared firmware code
  alone does not rebuild the examples.
