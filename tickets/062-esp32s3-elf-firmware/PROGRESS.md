# 062 - Progress

Updated: 2026-12-19 UTC

## State

R1, R2 (`bridge/src/qemu.rs`, `error.rs`, `target.rs`), R4 (`examples/README.md`)
and tests done. R3 belongs to the branch of 018.

## Next step

All fast tests, demo tests with QEMU, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-19: new error variant `FlashFile` instead of new fields in
  `FlashImage`: the public type keeps its fields.
- 2026-12-19: the ELF check comes before the size check, so an ELF of 4 MiB gets
  the ELF text too.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- emu018`, base code | 2 passed, 2 failed |
| same, with the change | 4 passed, 0 failed |

## Test changes

- TC-062-1: `invalid_flash_image_is_emu018`, see `docs/TEST_CHANGES.md`.

## Open problems

None.
