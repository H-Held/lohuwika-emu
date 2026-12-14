# 050 - Summary

- Result: done. `serve --flash-endurance <cycles> [--flash-endurance-action warn|error]`
  on esp32 and esp32s3: erases counted per 4 KiB sector; the first erase
  past the limit gives `warning EMU045` (once per sector) or `error EMU046`
  (session ends, exit 1).
- Merged into: dev (with 045, same branch)
- Version impact: Y (new serve options, codes EMU045, EMU046)
- Last complete progress: commit `6e25a43`, `tickets/045-esp32-validation-suite/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-13 | Hook `lohuwika_emu_flash_erase` added to ABI 1 without a new number | Same rule as the input functions: old models still work. |
| 2026-12-13 | Counter in the core, limit by the line `endurance <n> <warn\|error>` before the first run | Plain C core stays testable by the ABI host; no QEMU option needed. |
| 2026-12-13 | Report only, data stay correct | A test needs the report; stuck bits would need a fault model per flash chip. |
| 2026-12-13 | EMU045, EMU046 from the memory range EMU040 to EMU049 | Range reserved by 022. |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --test abi` | `ok. 11 passed` (4 new) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- flash_endurance flash_below` | `ok. 5 passed` |
| full run: see 045 SUMMARY | all ok |

## Test changes

- TC-050-1: `help_shows_every_command` gets the three help lines (docs/TEST_CHANGES.md).

## Not verified, open points

- Erase time stays instant (051).
