# 055 - Summary

- Result: done. `mem` with an ESP32 ELF and an ESP32-S3 module gives
  `error EMU011: firmware '<elf>' is not for esp32s3` (exit 1), as the
  reverse. Gap G7 of 045 closed.
- Merged into: dev
- Version impact: Y (as in `rd.md`; `mem` refuses input it took before)
- Last complete progress: none; no `PROGRESS.md` on this branch (short
  ticket, one session). Code commit `4b3655f`.

## Cause

ESP-IDF maps of both chips have RTC FAST and RTC SLOW regions at addresses
known to both chips (`rtc_data_seg` 0x3ff80000, `rtc_slow_seg` 0x50000000).
With S3 types, the overflow rule of `layout::usage` (esp-idf-size
accounting) placed ESP32 IRAM and DRAM sections, which lie between these
regions, as `<section>_overflow` of RTC FAST. No section stayed unplaced,
so no `EMU011`.

## Fix

`layout::foreign_regions`: linker regions (not `*default*`, not empty)
whose start lies in no memory type window of the module's chip.
`static_report` refuses the ELF (`EMU011`) if any exists. Real maps
(ESP-IDF `mem` example, both chips): no foreign region on the own chip;
6 of 10 (ESP32 map, S3 types) and 6 of 8 (S3 map, ESP32 types) foreign.
Accounting of valid ELFs unchanged.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | Check linker regions of the map, not sections or the image header | Map is always read by `mem`; `.bin` (chip id in header) is optional. Overflow rule stays as in esp-idf-size. |
| 2026-12-14 | Test name `gap_mem_refuses_...` kept, only `#[ignore]` removed, body unchanged | Same as 050 with G1: removing the skip makes the expectation stricter; no Test-Change entry (no expectation, limit or golden data changed). |
| 2026-12-14 | Version impact Y as in `rd.md`, entry under "Fixed" | Ticket field wins. |

## Requirements and checks

No `eval.md` in the ticket folder. Checks derived from R1 and the
positive/negative rule:

| Check | Kind | Result |
|---|---|---|
| R1: `gap_mem_refuses_an_esp32_elf_for_an_esp32s3_module` passes without `#[ignore]` | negative | pass; fails without the fix (`left: Some(0)`, `right: Some(1)`) |
| `memory_fill_of_validate`: both validate ELFs with own module exit 0; S3 ELF with ESP32 module `EMU011` | positive + negative | pass |
| unit `esp32_firmware_needs_an_esp32_module` (ESP32 module ok, S3 module `EMU011 ... is not for esp32s3`) | positive + negative | pass; fails without the fix |
| unit `regions_of_the_own_chip_are_known` / `regions_of_the_other_chip_are_foreign` (real region lists, both directions) | positive / negative | pass |
| `mem::*` tests of `esp32` (real `mem` example ELFs) | positive | pass, except local-only `mem_equals_idf_size` |

## Tests

Local: rustc/clippy 1.97.0 (CI pins 1.100.0, not installed here). Not Docker.

| Command | Result (summary line) |
|---|---|
| `cargo fmt --check` | ok |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | ok, no warnings (1.97.0) |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | all ok: 28 binaries, 307 passed, 0 failed, 4 ignored |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- mem:: validation_runtime --skip speed_slow --test-threads 4` | `FAILED. 32 passed; 1 failed; 8 ignored` - only `mem::speed_medium::mem_equals_idf_size`: `No module named esp_idf_size` (local Python without the module, not this change) |
| same, `gap_mem_refuses` alone, 3 runs | 0.02 s each (class medium: needs the example build) |

Not run: `speed_slow` (`nvs_rewrites_and_sector_erases_keep_working`, does
not touch `mem`).

## Test changes

None (skip removed, see Decisions).

## Not verified, open points

- `mem_equals_idf_size` not run locally (needs `esp_idf_size` in
  `downloads/esp32/python`); CI or Docker run needed.
- Clippy with pinned 1.100.0 not run.
