# 043 - ESP32 ROM lookup in the prebuilt package - Eval

## Setup

Linux x86_64, inputs of `scripts/package.sh` built (018, `docs/PACKAGE.md`):

```sh
sh scripts/fetch-esp32.sh
sh scripts/build-examples-esp32.sh
scripts/package.sh
unzip dist/lohuwika-emu-*-x86_64-unknown-linux-gnu.zip -d /tmp/pkg
export LOHUWIKA_EMU_PACKAGE_DIR=/tmp/pkg
export ESP32_ROM_PATH=$PWD/downloads/esp32/rom/esp32-v3-rom.bin
export ESP32_ROM_APP_PATH=$PWD/downloads/esp32/rom/esp32-v3-rom-app.bin
```

On the 018 branch before the rename the package variable is
`MSPICE_EMU_PACKAGE_DIR`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `cargo test -p lohuwika-emu-bridge --release --locked --test rom esp32_roms` (cases: from both variables; from the cache; downloaded into the cache) | all pass; both images in `<cache>/rom/` with the SHA-256 of `fetch-esp32-rom.sh`; no download when variables or cache serve |
| C2 | R1 | negative | `cargo test -p lohuwika-emu-bridge --release --locked --test rom esp32_rom_fails` (cases: wrong hash by variable and by download; download error) | `EMU028`, text `ESP32 ROM '<file>' not available: <cause>; copy it to '<cache>/rom' or set <variable>`; no partial file in the cache |
| C3 | R1 | negative | `ESP32_ROM_PATH=/nonexistent "$LOHUWIKA_EMU_PACKAGE_DIR/lohuwika-emu" serve --target esp32 --firmware "$LOHUWIKA_EMU_PACKAGE_DIR/examples/esp32/blink.bin" </dev/null` | exit 1, empty stdout, one stderr line starting `error EMU028: ESP32 ROM 'esp32-v3-rom.bin' not available: ESP32_ROM_PATH '/nonexistent': ` |
| C4 | R2 | positive | `find "$LOHUWIKA_EMU_PACKAGE_DIR" -name 'esp32*rom*.bin'`; `"$LOHUWIKA_EMU_PACKAGE_DIR/lohuwika-emu" list-targets` with empty cache | no ROM file found; line `esp32` ends with ` available` |
| C5 | R2 | negative | in a copy of the package delete `emulators/esp32/qemu/bin/qemu-system-xtensa`, run `list-targets` | line `esp32` does not end with ` available` |
| C6 | R3 | positive | without network (container `--network none`): `cargo test --release --locked -p lohuwika-emu --test package_run package_runs_esp32_blink_offline -- --ignored` | 1 passed; GPIO2 edges every 1 ms |
| C7 | R3 | negative | same, `ESP32_ROM_APP_PATH` set to a copy with one byte changed | test fails; stderr has `error EMU028` with found and expected SHA-256 |

## Required tests

- `rom`, `package_run -- --ignored` (with the variables of Setup and
  `ESP32S3_ROM_PATH`), and all fast tests.

## Done when

- All checks and required tests pass.
