# 082 - Summary

Merged: 2026-12-22 into `dev`. Version impact: Z.

## Result

`gpio_in` builds for `esp32` and `esp32s3` again. Both `CMakeLists.txt` name only
`components/lohuwika_gpio_in` instead of the whole folder `examples/components`, which
pulled in `lohuwika_ble` (needs `bt`). On a failed example build the script prints the last
40 lines of the build log to standard error before `BUILD001`.

## Decisions

- 2026-12-21: log to standard error, no artifact step: `.github/` is protected.
- 2026-12-22: the log of the failed builds was never kept, so its decisive line is not
  known. Evidence for the cause: this one change made the build green.

## Tests

| Check | Result |
|---|---|
| C1, C5 | [CI run 50918141732](https://github.com/H-Held/lohuwika-emu/actions/runs/50918141732) on `7100c34`: job "Emulators" green, ESP32 cache not found, so both `gpio_in.bin` built new; 4 `gpio_in` tests ok on both chips |
| C2 | red `dev` runs before, last on `0a83e3d`: `BUILD001` |
| C3 | not run directly: `build.ninja` is not kept by CI |
| C4 | `fail_log` tested alone (exit 1, 40 log lines, then `BUILD001`); not with a real syntax error |

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` on 44b43d3, Windows 11 | 397 passed, 0 failed |
| `cargo fmt --all --check` | ok |

## Test changes

None.

## Not verified, open points

- C3 and C4 as above: no ESP-IDF on the build PC.

## Last complete PROGRESS.md

None, one session.
