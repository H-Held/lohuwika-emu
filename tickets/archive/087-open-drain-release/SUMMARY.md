# 087 - Summary

- Result: done. An open-drain output 1 releases the line on both chips:
  QEMU patch `qemu/patches/0025-esp32-open-drain-release.patch` lets a pad
  with `GPIO_PINn_PAD_DRIVER` and `GPIO_OUT` 1 read the level outside (the
  engine's level, else the pull-up) in `GPIO_IN`, `GPIO_IN1`, interrupts and
  wake-up (wired AND). Output 0 drives 0; push-pull keeps its own output.
  The gap tests `esp32_gap_087`, `esp32s3_gap_087` run without `#[ignore]`
  and pass; `open_drain_today` is removed (TC-087-1).
- Merged into: dev
- Version impact: Z (bug fix)
- Last complete progress: commit `3ff2aed`, `tickets/087-open-drain-release/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | Patch number 0025, one line of context | 0023 is emu#091, 0024 emu#086; 0024 changes the same function, the patch applies with and without it (checked both) |
| 2026-12-25 | R3: the endpoint still reports level 1 for a released pad | LoHuWiKa `docs/protocol/DRAFT.md` has only levels 0 and 1 and no released state; a released level needs a protocol change there first |
| 2026-12-25 | New matrix firmware command `push-pull <0\|1>` (`GPIO_MODE_INPUT_OUTPUT`, answer `ok <level read>`), no matrix function | C2 needs a push-pull read-back; `output` answers only `ok` (small deviation: firmware change not named in rd.md) |
| 2026-12-25 | Only pads that output `GPIO_OUT` release | Peripheral signals through the GPIO matrix (I2C open drain, emu#088) are out of scope |
| 2026-12-25 | `fixed()` and the gap mode as emu#086 | Gap tests still run the closed cells; a gap test without cells fails |

## Rejected approaches

- No edge for a released pad: the `out` session expects level 1 after
  `open-drain 1`, and the protocol has no released level.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `f4f71ed`, after merging `origin/dev` with 073, 091, 093, 086) | summed: 748 passed, 2 failed, 7 ignored; `esp32` `203 passed; 2 failed; 7 ignored`; the 2 failures: `wifi::speed_medium::esp32_fetches_the_page_through_the_access_point` `test needs port 18080 free: Address already in use (os error 98)` (port used by another process on the machine) and the `esp32s3` one after it (`Once instance has previously been poisoned`) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 fetches_the_page_through_the_access_point` (same tree, right after) | `ok. 2 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- matrix::speed_medium::esp32_gap_087 matrix::speed_medium::esp32s3_gap_087 matrix::speed_medium::drive` with the QEMU of `dev` (before 087) | both gap tests fail, e.g. `esp32: GPIO4 open-drain: host drives 0: '4 open-drain 1': answer 'ok 1', expected 'ok 0'`; `drive` passes (C2 unchanged) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix -- --include-ignored` with 0025 and `open_drain_today` put back temporarily | gap_087 both pass (C1), `drive` passes (C2), `open_drain_today` fails (C3); gap tests of 088 to 090 fail as expected (still ignored) |
| `cargo fmt --check`, clippy `-D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok` |

Required test `... matrix -- --include-ignored`: the 087 tests pass; the
ignored gap tests of emu#088, emu#089, emu#090 fail by design.

## Test changes

TC-087-1: `#[ignore]` of `esp32_gap_087`, `esp32s3_gap_087` removed, bodies
unchanged; `open_drain_today` removed (rd.md R4); new
`the_open_drain_cells_of_087_run` and
`drive::push_pull_and_open_drain_low_keep_their_own_level`.

## Open points

- R3: a released (not driven) level in the protocol: LoHuWiKa first.
- Shared downloads: QEMU (patch 0025) and the matrix firmware (command
  `push-pull`) must be rebuilt; the `drive` test needs the new firmware.
- Open drain of peripheral signals (I2C) stays with emu#088.
