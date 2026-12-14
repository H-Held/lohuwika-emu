# 058 - CI red since 045: QEMU tests run where no QEMU is - Summary

## Done

- R1: `cli/tests/esp32/validation_pins.rs` `mod speed_medium` is Linux
  only (`b9a412f`), as the other esp32 test modules.
- R2: `.github/workflows/rust.yml`: Linux "Test" step skips `speed_slow`
  like `speed_medium`; job "emulators" runs `speed_medium speed_slow`.
  Comment and both step names name `speed_slow` (`31eadac`, Decision:
  Henry, 2026-12-14, `decisions/closed/2026-12-14-058-ci-speed-slow.md`).

## Checks (CI run 49329838389, all 5 jobs green)

| # | Result |
|---|---|
| C1 | macos-15, windows-2025 "Test" green, `validation_pins` not run |
| C2 | emulators job: 4 `validation_pins::speed_medium` tests ok |
| C3 | ubuntu "Test" green, `nvs_rewrites_and_sector_erases_keep_working` not run there; runs ok in emulators job |

## Test changes

None (test gating only, no expected value changed).
