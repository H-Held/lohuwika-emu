# 057 - Summary

- Result: done. Review of 021, 022, 023, 030 to 042, 044, 045, 050: 16
  findings (F1 to F16). 2 fixed (F1, F2), 3 bugs as new tickets 059 to 061
  (F5, F7, F8), 11 kept with reason. No behaviour change: same error codes
  and texts, no expected test value changed, no test merged or removed.
- Merged into: `dev`
- Version impact: none (CHANGELOG entry marked `(Z)`, the format needs one)
- Report: [docs/reviews/2026-12-14-057-cleanup.md](../../docs/reviews/2026-12-14-057-cleanup.md)
  (findings, changes, benchmark, skipped files).
- Base: `dev` `bdc38f8`.

## Findings

| # | File | Kind | Result |
|---|---|---|---|
| F1 | `bridge/src/upload/mod.rs` | duplication (block count twice) | fixed `39443fc` |
| F2 | `bridge/src/upload/port.rs` | other (`let mut stream = stream;`) | fixed `39443fc` |
| F3 | `bridge/src/upload/tests.rs` | duplication (fake chip frame time) | kept: fake chip stays independent of the code under test |
| F4 | `bridge/src/upload/mod.rs` | dead code (`pub fn Host::level`) | kept: public item of the bridge crate |
| F5 | `bridge/src/upload/port.rs` | bug (resend at fixed 115200 baud) | new ticket 060 |
| F6 | `bridge/src/upload/port.rs` | duplication (UART0 RX event twice) | kept: 060 changes this code |
| F7 | `bridge/src/mem/layout.rs` | bug (`split_regions` endless loop, repro) | new ticket 059 |
| F8 | `bridge/src/mem/runtime.rs` | bug (cut long line parsed, repro) | new ticket 061 |
| F9 | `bridge/src/mem/mod.rs`, `bridge/src/radio/medium.rs` | duplication (`json_string`) | kept: 055 area, 025 |
| F10 | `bridge/src/mem/mod.rs` | naming (`beside`) | kept: 055 area |
| F11 | `bridge/src/mem/mod.rs`, `cli/src/commands.rs` | duplication (PSRAM text) | kept: 055 area, 028 |
| F12 | `bridge/src/mem/mapfile.rs` | other (last section without blank line dropped) | kept: GNU ld writes the blank line; esp-idf-size not checked |
| F13 | `bridge/src/qemu.rs`, `renode.rs`, `simavr.rs` | duplication (`frame_bits`) | kept: 025/028 |
| F14 | `bridge/src/qemu_reference.rs`, `bridge/src/module.rs` | duplicate test | kept: not exactly the same |
| F15 | `bridge/src/module.rs` | other (`Module::json` no escape) | kept: built-in names only |
| F16 | `bridge/tests/input_only.rs` | duplication (`PinInfo` from caps) | kept: `endpoint.rs` 028 area |

Details per finding: see the report.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | `bridge/src/mem/mod.rs`, `elf.rs` treated as 055 area | the ELF chip check of 055 goes into `static_report` |
| 2026-12-14 | files of branches 025 and 028 (about to merge) not changed | avoid conflicts; listed as skipped |
| 2026-12-14 | F3 not changed | fake chip with an own formula also catches a wrong `frame_ps` |
| 2026-12-14 | review report in `docs/reviews/` and CHANGELOG entry although `docs/` and `CHANGELOG.md` are 018 area | Henry's order of 2026-12-11 and merge rules; new file and one entry under "Changed" (025/028 add under "Added"), as 029 |
| 2026-12-14 | 3 bugs as 3 tickets | different files and fixes |
| 2026-12-14 | speed_slow not run | changed code (upload host) covered by fast unit tests and speed_medium upload tests |

## Eval checks

| # | Result |
|---|---|
| C1 | pass: findings table here and in the report, each with file, kind, result |
| C2 | pass: only code files `bridge/src/upload/mod.rs`, `port.rs` (F1, F2); `tickets/`, `docs/reviews/`, `CHANGELOG.md` are ticket admin |
| C3 | pass with environment failures: see Tests |
| C4 | pass: upload negative tests (`EMU050` to `EMU053`, `EMU010`) green, same texts; unit tests `image_larger_than_flash_is_emu052`, `rom_error_status_is_emu053`, `missing_reply_is_emu053_after_the_timeout`, `md5_mismatch_is_emu053`, `en_not_connected_is_emu051_with_the_reason` green; other tickets' code unchanged |
| C5 | pass: no behaviour change (block count same value, same binding); bugs F5, F7, F8 link tickets 060, 059, 061 |
| C6 | pass: no test merged or removed |
| C7 | pass: no test file changed |
| C8 | pass: no file of 018 (except the new report and one CHANGELOG entry), 020, 025, 028, 055, 058 areas or branch diffs changed |

## Tests

| Command | Result |
|---|---|
| `cargo fmt --check` | pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `cargo deny check` | `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 304 passed, 0 failed, 4 ignored |
| `cargo test --workspace --release --locked -- speed_medium` | 72 passed, 56 failed, 9 ignored. Environment: `avr.rs` 26, `stm32.rs` 17, `rtl.rs` 10 fail with `NotFound` (shared `downloads/` holds only the fresh ESP32 builds, no simavr/Renode/RTL). `esp32.rs`: 72 passed, 3 failed: `mem::speed_medium::mem_equals_idf_size` (known local failure, no `esp_idf_size` Python module), `validation_runtime::speed_medium::memory_fill_of_validate` (`EMU011 ... validate.elf not found`, fails on base too), `speed_medium::uart_echo_runs_are_identical` (passes alone on this branch and on base: load flake in the full run) |
| `cargo test --release -p lohuwika-emu --test esp32 -- uart_echo_runs_are_identical memory_fill_of_validate` (branch) | 1 passed, 1 failed (`memory_fill_of_validate`, same as base) |
| speed_slow | not run (see Decisions) |

## Test changes

- None.

## Skipped files for the next cleanup

- Branches 025/028: `qemu/` (patches 0010+, hooks), `simavr/`, `renode/`,
  `bridge/src/{adapter,child,error,lib,line_child,paths,qemu,renode,rom,rtl,scripted,script,simavr,target,types}.rs`,
  `bridge/src/protocol/`, `bridge/src/radio/`, `bridge/include/`,
  `bridge/tests/{abi,client,power,protocol,radio,rom,script,target}`,
  `cli/src/commands.rs`, `cli/tests/` (`avr`, `cli`, `common`, `stm32`,
  `esp32`, `esp32/`), `examples/`. Kept findings F9, F11, F13, F16.
- 018: `scripts/`, `docs/`, `THIRD_PARTY.md`. 020: `cli/tests/esp32.rs`,
  `examples/esp32s3/demo`, `examples/README.md`. 055: `bridge/src/mem/mod.rs`,
  `elf.rs`, `cli/tests/esp32/validation_runtime.rs` (F9 to F11). 058:
  `cli/tests/esp32/validation_pins.rs`.
