# 100 - Progress

Updated: 2026-12-30 20:20 UTC

## State

Both workflow changes and the `Need` line are in, as Henry decided (A). New test
`windows_package_without_the_esp32_example_stops` (C4). C1 and C3 cannot pass yet: both package jobs stop before the
changed steps, for two older reasons (below). Both need more lines in `.github/`, so a new question is open:
[decision](../../decisions/open/2026-12-30-100-package-jobs-toolchains.md).

## Next step

After the answer: change the jobs, run them by hand (`workflow_dispatch`) on this branch, C1 and C3, full run, merge.

## Decisions and assumptions

- 2026-12-30: C4 is a permanent test in `cli/tests/package_windows.rs`. It needs `pwsh`, which only the Windows runner has.

## Tests

| Command | Result |
|---|---|
| Run 52799009494 (`workflow_dispatch`, commit 340dfb5b), job "Test (windows-2025)" with `package_windows` (C4) | pass |
| the same, jobs "Test (ubuntu-24.04)", "Test (macos-15)", "Dependencies and licences" | pass |
| the same, job "Package (Linux x86_64, Ubuntu 22.04)" (C1) | fails in step "Emulators and examples": `avr-gcc: /lib/x86_64-linux-gnu/libc.so.6: version 'GLIBC_2.36' not found`, `error BUILD001: blink does not compile`. Ubuntu 22.04 has glibc 2.35 |
| the same, job "QEMU for Windows" (C3) | fails in step "ESP32-S3 and STM32 examples": `error EMU008: target 'esp32s3' needs 'downloads/esp32/esp-idf-v6.1.1'; run scripts/fetch-esp32.sh` |

## Test changes

None.
