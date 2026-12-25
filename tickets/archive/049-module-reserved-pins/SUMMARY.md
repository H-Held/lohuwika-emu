# 049 - Summary

- Result: with `serve --module` the pins the module uses for flash and PSRAM
  offer no mode. Mapping one is `P0010`
  `invalid value for 'pin' in 'pinmap': GPIO6 is used by the flash of module '<name>'`
  (or `by the PSRAM`). Without `--module` nothing changes.
- Merged into: dev
- Version impact: Y
- Last complete progress: commit `20f9d77`, `tickets/049-module-reserved-pins/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | Taken pins stay in `hello`, without a mode | a pin missing there is `P0002` (DRAFT.md 9.2); the ticket wants `P0010` with the reason |
| 2026-12-19 | `in` is refused like `out` | the pad is not free |
| 2026-12-19 | New `Adapter::pin_refused`; closure of `Pinmap::check_with` also gets the mode | reason for every mode, not only `out` |

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` on `b8108e0` | 561 passed, 0 failed, 10 ignored (known gaps) |
| `module_refuses_its_flash_and_psram_pins`, `every_module_starts_and_lists_the_chip_pins`, `pins_of_the_module_are_refused_with_the_reason` without the module check | all 3 fail |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

- TC-049-1: `module_refuses_its_flash_and_psram_pins` no longer ignored.
- TC-049-2: pin list per module without modes on the taken pins. See
  `docs/TEST_CHANGES.md`.

## Not verified, open points

- GPIO26 is refused on every ESP32-S3 module, as the ticket says. Not checked:
  the ESP32-S3-MINI-1 without PSRAM may have it on a module pin.
- Windows, macOS and WSL not run here.
