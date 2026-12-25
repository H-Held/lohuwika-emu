# 080 - Progress

Updated: 2026-12-25 01:25 UTC

## State

Firmware `examples/<chip>/memory` (component
`examples/components/lohuwika_memory`) and host test
`cli/tests/esp32/memory_matrix.rs` done; all checks pass on all 20 modules,
no gap. Times measured (docs/esp32-memory-matrix.md).

## Next step

Full run with hold.sh, then merge.

## Decisions and assumptions

- 2026-12-25: own firmware `memory` instead of more commands in `validate`:
  `validate.bin` is shared by running tests of other worktrees; a custom
  partition table (data partition at the end of the 4 MiB image) is needed.

- 2026-12-25: advance in 2 ms slices in the test (ESP32 NVS work runs
  about 100x slower than real time; a 20 ms advance hit the 10 s limit).
- 2026-12-25: seed env `LOHUWIKA_EMU_MATRIX_SEED` shared with 079.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 memory_matrix` (each test alone, 3 runs) | all ok; medians in docs/esp32-memory-matrix.md |

## Test changes

None.

## Open problems

None yet.
