# 062 - Summary

- Result: `serve` for `esp32s3` and `esp32` says when the firmware is an ELF
  file or cannot be read (both `EMU018`); `examples/README.md` names the file
  that starts. R3 (package) is open and belongs to 018.
- Merged into: dev
- Version impact: Z
- Last complete progress: commit `0c41194`, `tickets/062-esp32s3-elf-firmware/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | New error variant `FlashFile`, `FlashImage` unchanged | the public type keeps its fields |
| 2026-12-19 | ELF check before the size check | an ELF of exactly 4 MiB gets the ELF text too |
| 2026-12-19 | R3 and C6 left to 018 | `eval.md` allows it; the package scripts exist only on the locked branch of 018 |

## Rejected approaches

- None.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- emu018` on base code | 2 passed, 2 failed (old text) |
| same, with the change (C1 to C4) | 4 passed, 0 failed |
| `serve` with the real `esp32s3-demo.elf`, both targets (C1, C2) | exit 1, `EMU018` with the ELF text |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- demo::` (C5, QEMU, `demo.bin`) | 3 passed, 0 failed |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 384 passed, 0 failed, 3 ignored |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

- TC-062-1: `invalid_flash_image_is_emu018`: a missing file expects the text
  with the system error (R2). See `docs/TEST_CHANGES.md`.

## Not verified, open points

- R3, C6: the package of 018 must ship `esp32s3-demo.bin` (from `demo.bin`)
  next to the ELF. `scripts/package.sh` on `ticket/018-prebuilt-emulators` does
  not name a demo file yet.
- Windows not run.
