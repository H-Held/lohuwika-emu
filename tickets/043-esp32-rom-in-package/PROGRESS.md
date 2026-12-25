# 043 - Progress

Updated: 2026-12-25 23:11 UTC

## State

Implementation done: `bridge/src/rom.rs` finds any ROM image (`Rom`,
`Lookup`, `find`); `rom_dir` (ESP32-S3) is a wrapper. `qemu.rs`: every chip
lists its images (`roms`) and their development folder (`rom_dir`); esp32:
`downloads/esp32/rom`. `target.rs`: esp32 needs QEMU only. Package scripts
ship `examples/esp32/`. Tests: `bridge/tests/rom.rs` (`esp32_roms_*`,
`esp32_rom_fails_*`), `classic.rs`, package tests, `package_runs_esp32_blink_offline`.

## Next step

Full test run (second, `--no-fail-fast`, waits for the machine lock), then
merge. Eval C1 to C7 done.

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
| `package.sh` on this host (stand-ins for dpkg-query, apt-get, patchelf), `sha256sum -c SHA256SUMS` | both archives `OK` |
| C4: `find <pkg> -name '*rom*.bin'`; `list-targets` with empty cache | no file; `esp32 ... available` |
| C3: `ESP32_ROM_PATH=/nonexistent serve --target esp32 --firmware <pkg>/examples/esp32/blink.bin` | exit 1, stdout empty, one line `error EMU028: ESP32 ROM 'esp32-v3-rom.bin' not available: ESP32_ROM_PATH '/nonexistent': No such file or directory (os error 2); copy it to '<cache>/lohuwika-emu/rom' or set ESP32_ROM_PATH` |
| C5: copy without `qemu-system-xtensa`, `list-targets` | `esp32 ... not built` |
| C6: `unshare -rn` (no network, loopback up), `package_run --ignored` with the three ROM variables | `ok. 6 passed; 0 failed` |
| C7: same, `ESP32_ROM_APP_PATH` with byte 101 changed | FAILED; `error EMU028 ... has SHA-256 07e2...dabc, expected 6d32...8442; ...`; cache holds only `esp32-v3-rom.bin` |
| Real download: empty cache, no variables, `serve --target esp32` from the package | both images in `<cache>/lohuwika-emu/rom/` with the pinned SHA-256 |
| Full run 1 at `7e8e30a` (`cargo test --workspace --release --locked`) | stopped after `esp32`: `227 passed; 1 failed`: `espnow::speed_medium::esp32_receiver_gets_the_counters_in_order` "serve did not exit within 10 s" (load about 12); alone 3 x `ok`, 9.4 to 9.7 s |

## Test changes

TC-043-1, TC-043-2: see `docs/TEST_CHANGES.md`.

## Open problems

- CI package job (`.github/workflows/rust.yml`, protected) does not pass
  `ESP32_ROM_PATH`, `ESP32_ROM_APP_PATH` to the container: the new
  `package_runs_esp32_blink_offline` fails there until Henry allows the change.
