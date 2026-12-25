# 043 - Progress

Updated: 2026-12-25 22:31 UTC

## State

Implementation done: `bridge/src/rom.rs` finds any ROM image (`Rom`,
`Lookup`, `find`); `rom_dir` (ESP32-S3) is a wrapper. `qemu.rs`: every chip
lists its images (`roms`) and their development folder (`rom_dir`); esp32:
`downloads/esp32/rom`. `target.rs`: esp32 needs QEMU only. Package scripts
ship `examples/esp32/`. Tests: `bridge/tests/rom.rs` (`esp32_roms_*`,
`esp32_rom_fails_*`), `classic.rs`, package tests, `package_runs_esp32_blink_offline`.

## Next step

Real package on this host, eval C3 to C7, full test run, merge.

## Decisions and assumptions

- 2026-12-25: order per image as for esp32s3: variable, development folder
  (`downloads/esp32/rom/` of `fetch-esp32-rom.sh`; the repository layout keeps
  working without cache), cache, download. A damaged file in that folder is
  `EMU028`, never replaced (same as the ESP32-S3 build ROM).
- 2026-12-25: `package.ps1` ships `examples\esp32\` only when present (no
  `Need`): the CI artifact `qemu-windows` (`.github/`, protected) carries only
  `examples/esp32s3/*.bin`; a `Need` would break the Windows job.
- 2026-12-25: `pwsh` 7.4.6 unpacked into the temp folder of this ticket to run
  `package_windows` here.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test -p lohuwika-emu-bridge --release --locked --test rom` | `ok. 19 passed; 0 failed` |
| `cargo test -p lohuwika-emu --release --locked --test esp32 -- --skip speed_medium --skip speed_slow` | `ok. 38 passed; 0 failed` |
| `cargo test -p lohuwika-emu --release --locked --test package --test package_windows` (with pwsh) | `ok. 11 passed`, `ok. 5 passed` |

## Test changes

TC-043-1, TC-043-2: see `docs/TEST_CHANGES.md`.

## Open problems

- CI package job (`.github/workflows/rust.yml`, protected) does not pass
  `ESP32_ROM_PATH`, `ESP32_ROM_APP_PATH` to the container: the new
  `package_runs_esp32_blink_offline` fails there until Henry allows the change.
