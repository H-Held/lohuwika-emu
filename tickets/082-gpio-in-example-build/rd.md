# 082 - Bug: `gpio_in` example does not build, CI red on `dev`

- Status: in-progress
- Difficulty: easy (one path in two CMake files, one script line)
- Task: none
- Requested by: Henry
- Locked by: H-Held
- Base: dev
- Branch: ticket/082-gpio-in-example-build
- Merge into: dev
- Needs: none
- Related: 027 (component `lohuwika_ble`), 046 (`gpio_in`)
- Decision: none
- Version impact: Z

## Goal

CI on `dev` green again. Job "Emulators" fails in every finished run since
2026-12-20 00:03 UTC.

## Findings

- 2026-12-21, run on `d3c00d6`: `error BUILD001: gpio_in does not build, see
  downloads/examples/esp32s3/build-gpio_in.log`. The log itself is not kept by CI.
- Last green run: 2026-12-19 19:46 UTC (`cdcfa65c`). `ed359cf` (2026-12-19
  23:48 UTC) added `examples/components/lohuwika_ble`.
- `examples/{esp32,esp32s3}/gpio_in/CMakeLists.txt` line 4 takes the whole folder
  `examples/components`. `lohuwika_ble` requires `bt`; `gpio_in` does not enable it.
  All other examples name single components.
- Cause (assumed, build log not seen): `lohuwika_ble` is built into `gpio_in`.

## Requirements

- R1: `gpio_in` builds for `esp32` and `esp32s3`. Both `CMakeLists.txt` name only
  `components/lohuwika_gpio_in`.
- R2: When an example build fails, the script prints the last 40 lines of the build
  log to standard error before `BUILD001`.

## Edge cases and errors

- Example does not build: `BUILD001` as today, exit code not 0, end of the log above it.

## Affected areas

- `examples/esp32/gpio_in/CMakeLists.txt`, `examples/esp32s3/gpio_in/CMakeLists.txt`
- `scripts/build-examples-esp32.sh`: end of the log on failure.
- `CHANGELOG.md`

## Out of scope

- Component `lohuwika_ble` and the BLE example stay unchanged.

## Decisions and assumptions

- 2026-12-21: log goes to standard error, no artifact step: `.github/` is protected.
- 2026-12-21: cause assumed. If the build log shows another cause: fix that one, note
  it in `SUMMARY.md`.
