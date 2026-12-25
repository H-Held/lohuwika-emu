# 087 - Progress

Updated: 2026-12-25 06:05 UTC

## State

Done on the branch: patch `0025-esp32-open-drain-release.patch`, matrix
firmware command `push-pull`, gap tests of 087 without `#[ignore]`,
`open_drain_today` removed (TC-087-1), docs, changelog. QEMU and the matrix
firmware are built in the ticket's own downloads tree.

## Next step

Wait for the machine lock (`hold.sh 087`), merge `origin/dev` (086 may
have merged: combine `fixed()`), full run, merge into `dev`.

## Decisions and assumptions

- 2026-12-25: patch number 0025: 0023 belongs to emu#091, 0024 to emu#086
  (branch `ticket/086-esp32-pad-pulls`). The patch must apply with and
  without 0024, because 0024 changes the same function. One line of
  context; checked: applies on both.
- 2026-12-25: R3: the protocol (LoHuWiKa `docs/protocol/DRAFT.md`, section
  6 and `edge`) has only levels 0 and 1 and no released state, so the
  endpoint keeps reporting 1 for a released pin. No protocol change here.
- 2026-12-25: C2 needs a push-pull read-back; the firmware had none
  (`output` answers `ok`). New command `push-pull <0|1>`
  (`GPIO_MODE_INPUT_OUTPUT`, answer `ok <level read>`), no matrix function.
- 2026-12-25: only pads that output `GPIO_OUT` release; peripheral signals
  with open drain (I2C, emu#088) are not covered.
- 2026-12-25: `fixed()` and the gap mode as on branch 086, so both merge.

## Rejected approaches

- Reporting no edge for a released pad: the `out` session expects level 1
  after `open-drain 1`, and the protocol has no released level (R3).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- matrix::speed_medium::esp32_gap_087 matrix::speed_medium::esp32s3_gap_087 matrix::speed_medium::drive` with the QEMU of `dev` | gap tests FAILED (`host drives 0: '4 open-drain 1': answer 'ok 1', expected 'ok 0'`), `drive` ok |
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix -- --include-ignored` with patch 0025 and `open_drain_today` put back temporarily | gap_087 both ok, `drive` ok, `the_open_drain_cells_of_087_run` ok, `open_drain_today` FAILED (C3); `matrix: esp32: 375 cells, 176 pass, 174 ignored, 25 not run`; `matrix: esp32s3: 545 cells, 335 pass, 180 ignored, 30 not run`; other gap tests fail as expected; 2 `memory_matrix` tests timed out under load |
| `cargo test --release --locked -p lohuwika-emu --test esp32 memory_matrix` | `ok. 10 passed; 0 failed` |

## Test changes

TC-087-1: `#[ignore]` of `esp32_gap_087`, `esp32s3_gap_087` removed,
`open_drain_today` removed (rd.md R4).

## Open problems

- R3: a released level needs a protocol change in LoHuWiKa first.
- After the merge the shared QEMU and the shared matrix firmware must be
  rebuilt (patch 0025, command `push-pull`).
