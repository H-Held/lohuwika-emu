# 043 - Summary

- Result: done. `esp32` works from the package. Its two ROM images
  (`esp32-v3-rom.bin`, `esp32-v3-rom-app.bin`) come, per image, from
  `ESP32_ROM_PATH` / `ESP32_ROM_APP_PATH` (checked, copied into the cache),
  `downloads/esp32/rom/` (development), the cache or a checked download at the
  first start, as the ESP32-S3 ROM of 018 (`EMU028`, same text pattern).
  `list-targets` shows `esp32 available` with QEMU alone. Both packages ship
  `examples/esp32/` (Windows: when the input is there). ROMs are never
  shipped or committed.
- Merged into: dev
- Version impact: Z
- Last complete progress: commit `aba93b8`,
  `tickets/043-esp32-rom-in-package/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | `bridge/src/rom.rs`: generic `Rom`, `Lookup`, `find`; `rom_dir` (ESP32-S3) stays as a wrapper, its API and tests unchanged | one lookup for three images; no change of the 018 tests |
| 2026-12-25 | Order per image: variable, `downloads/esp32/rom/`, cache, download | the repository layout keeps working without cache; same order as the ESP32-S3 build ROM. A damaged file there is `EMU028`, never replaced |
| 2026-12-25 | `qemu.rs`: `Chip::roms` lists the images, `Chip::rom_dir` their development folder; `ESP32_ROMS` paths of `qemu.rs` removed, `target.rs` esp32 needs only QEMU | ROMs are no required build files any more (R2) |
| 2026-12-25 | `package.ps1` ships `examples\esp32\` only when present, no `Need` | CI artifact `qemu-windows` (`.github/`, protected) carries only `examples/esp32s3/*.bin`; a `Need` would break the Windows job. Ticket 100 and decision 100 |
| 2026-12-25 | All top-level `*.bin` of `downloads/examples/esp32/` are shipped (19 images, as for `esp32s3`) | same loop as the other examples; R3 asks for at least `blink.bin` |
| 2026-12-25 | C6 "without network" with `unshare -rn` (loopback up) instead of a Docker container | no Docker daemon here; CI job `package` needs ticket 100 for the ROM variables |
| 2026-12-25 | `pwsh` 7.4.6 unpacked into the temp folder to run `package_windows` here | the tests skip without `pwsh` |

## Rejected approaches

- Second field `rom_download` per image kind: one list of `Rom` per chip is simpler.

## Tests

| Command | Result (summary line) |
|---|---|
| Full run at `aba93b8` = merge state (`cargo test --workspace --release --locked --no-fail-fast`, with `pwsh`) | 41 binaries, 816 passed, 1 failed, 8 ignored; failed: `repository_passes_hygiene_check` (`HYG001`, `HYG002` on the local `dist/*.zip` of the package build); `dist/` moved out, `cargo test -p lohuwika-emu-hygiene` all `ok` |
| Full run 1 at `7e8e30a` (same code) | stopped after `esp32`: `227 passed; 1 failed`: `espnow::...::esp32_receiver_gets_the_counters_in_order` "serve did not exit within 10 s" at load about 12; alone 3 x `ok` (9.4 to 9.7 s); run 2 `ok` |
| `--test rom` (C1, C2) | `ok. 19 passed; 0 failed` (10 new `esp32_roms_*`, `esp32_rom_fails_*`) |
| `--test esp32` fast; `--test package`, `--test package_windows` (pwsh 7.4.6) | `ok. 38 passed`; `ok. 11 passed`; `ok. 5 passed` |
| `package.sh` on this host (stand-ins for dpkg-query, apt-get, patchelf); `sha256sum -c SHA256SUMS` | both archives `OK` |
| C3: `ESP32_ROM_PATH=/nonexistent serve --target esp32 --firmware <pkg>/examples/esp32/blink.bin` | exit 1, stdout empty, one line `error EMU028: ESP32 ROM 'esp32-v3-rom.bin' not available: ESP32_ROM_PATH '/nonexistent': No such file or directory (os error 2); copy it to '<cache>/lohuwika-emu/rom' or set ESP32_ROM_PATH` |
| C4: `find <pkg> -name '*rom*.bin'`; `list-targets`, empty cache | nothing; `esp32 ... available` |
| C5: package copy without `qemu-system-xtensa` | `esp32 ... not built` |
| C6: `unshare -rn` (no network), `package_run --ignored`, three ROM variables | `ok. 6 passed; 0 failed` (avr, esp32, esp32s3, stm32, rtl, list) |
| C7: same, `ESP32_ROM_APP_PATH` with one byte changed | FAILED as expected: `error EMU028 ... has SHA-256 07e2...dabc, expected 6d32...8442`; only `esp32-v3-rom.bin` in the cache |
| Real download: empty cache, no variables, `serve --target esp32` from the package | both images in the cache with the pinned SHA-256 |
| Negative proofs: ROMs back in `needs`; no ROM lookup for `esp32`; `esp32` out of the example loops | `list_targets_status_follows_the_build`, `missing_rom_is_emu028`, both package contents tests fail |
| fmt, clippy `-D warnings`, `cargo deny --locked check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |

## Test changes

- TC-043-1: `cli/tests/esp32/classic.rs`: ROMs no longer build files; missing
  ROM is `EMU028` (`missing_build_or_rom_is_emu008` split).
- TC-043-2: package tests list `examples/esp32/blink.bin`, the fetched ROMs
  as not-shipped inputs, and `esp32 available` in `package_run`.
- Details and proofs: `docs/TEST_CHANGES.md`.

## Open points

- CI job `package` passes no ESP32 ROM variables to its container, and the
  artifact `qemu-windows` has no `examples/esp32/`: ticket 100, decision
  `decisions/closed/2026-12-25-100-ci-esp32-package.md` (`.github/` is
  protected). Until then the next `package` job fails in
  `package_runs_esp32_blink_offline`.
- Ubuntu 22.04 container run (C6 as written) and the Windows package run:
  no Docker daemon, no Windows machine here.
- `espnow` test with a 10 s exit timeout failed once under load (see Tests).
