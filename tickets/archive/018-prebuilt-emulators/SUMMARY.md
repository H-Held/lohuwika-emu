# 018 - Summary

- Result: done. `scripts/package.sh` (Linux x86_64) and `scripts/package.ps1`
  (Windows x86_64) build one archive per platform with `lohuwika-emu`, the
  emulators below `emulators/`, the own Renode platform files as `renode/`,
  the example firmware, `licenses/`, `manifest.json` (SHA-256 and size per
  file), a source archive and `SHA256SUMS`. `lohuwika-emu` finds every
  program next to itself (R7), gets the ESP32-S3 ROM from
  `ESP32S3_ROM_PATH`, the build, the cache or a checked download (R10,
  `EMU028`), and names missing RTL system programs (R9). CI jobs `package`,
  `qemu-windows`, `package-windows` in `.github/workflows/rust.yml` (tags
  `v*` and by hand).
- Merged into: dev
- Version impact: Y (new feature)
- Last complete progress: commit `6163415`,
  `tickets/018-prebuilt-emulators/PROGRESS.md` (steps 1 to 7, decisions per
  step, TC-018-1, TC-018-2)

## Decisions

Steps 1 to 7 (2026-12-11): see the progress file. New since 2026-12-13:

| When | What | Why |
|---|---|---|
| 2026-12-13 | CI jobs of `package-job.yml` in `rust.yml` (trailer `Decision: Henry, 2026-12-13`) | Henry approved the proposal by mail |
| 2026-12-25 | Lock continued by Dennis's AI on Dennis's order (lock stale since 2026-12-15) | Dennis is the person named in the lock |
| 2026-12-25 | 018 files follow the rename MSpice to LoHuWiKa of dev (mechanical, `alter-name-fallback` lines kept) | Branch was older than the rename |
| 2026-12-25 | ROM lookup of R10 moved into `start_child` of dev (`qemu.rs`) | dev split `Qemu::start`; ESP-NOW boards start QEMU through `start_child` too |
| 2026-12-25 | Package ships `renode/` next to the program; `package.sh` and `package.ps1` stop with `missing renode/<file> in the repository` | Windows test of Henry (2026-12-21): `stm32f4`, `stm32g0` `EMU010`; lookup of emu#081 |
| 2026-12-25 | Demo flash image: already shipped (every `*.bin` at the top of `examples/esp32s3/`); package tests now list `demo.bin` and `esp32s3-demo.elf` | emu#062 R3 |
| 2026-12-25 | `bundle-libs.sh` compares the base name with the system list | glibc `ldd` on other hosts lists the loader as `/lib64/ld-linux-x86-64.so.2 => ...`; the copy failed |
| 2026-12-25 | `package_run.rs` esp32s3 blink runs 80 ms, not 60 ms (period, tolerance and count unchanged) | Boot now about 51 ms (dev since 053, 063); same length as `blink_edges` in `cli/tests/esp32.rs`. Test is new in 018, never on dev: no TC entry |

## Rejected approaches

- `renode/` below `emulators/`: emu#081 looks next to the program, not there.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked` (full run, commit `07b22d1`, QEMU rebuilt with the merged `build-qemu.sh`) | exit 0; summed 806 passed, 0 failed, 7 ignored (2 gap tests, 5 package runs) |
| `cargo test --release --locked -p lohuwika-emu --test package` (after `bundle-libs.sh` fix) | `ok. 11 passed; 0 failed`; without the fix `base_system_libraries_stay_out` FAILED (cp of the loader) |
| `package.sh` on this Arch host with stand-ins for `dpkg-query`, `apt-get`, `patchelf`; `sha256sum -c SHA256SUMS` | both archives `OK` (C1, C12) |
| `LOHUWIKA_EMU_PACKAGE_DIR=<unpacked> ESP32S3_ROM_PATH=<rom> cargo test ... --test package_run -- --ignored` (C2, C9, from another folder) | `ok. 5 passed; 0 failed` (avr, esp32s3 offline, stm32f4, stm32g0, rtl) |
| C15: `ESP32S3_ROM_PATH` with one changed byte | `error EMU028 ... has SHA-256 455d...0bb4, expected b5c7...9913; copy it to '<cache>/lohuwika-emu/rom' ...`, exit 1, cache empty |
| C8: one changed byte in the Linux archive, `sha256sum -c` | archive named `FEHLSCHLAG` (failed), exit 1 |
| C5: `unzip -l` of both archives for `lohuwika-rtl` | 0 hits |
| `package_windows` | 5 passed without `pwsh` here (they say so); checked with `pwsh` on 2026-12-11; CI runs them |
| fmt, clippy `-D warnings`, `cargo deny --locked check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |

## Open points

- C3, C10, C11 and the Ubuntu 22.04 part of C2: no Docker daemon and no
  Windows machine here. The CI jobs `package` (fresh `ubuntu:22.04`, no
  network) and `package-windows` run them on the first tag or by hand;
  Henry's Windows re-test of the package (STM32 now with `renode/`).
- `package-windows` runs only `list-targets`; a run of the STM32 blink there
  would have caught the `renode/` gap earlier (proposal for Henry).
- Written offer text in `licenses/SOURCE.md` `(assumed)`: legal wording for
  Henry (step 3).
- emu#043 (ESP32 ROMs in the package) can start now.
