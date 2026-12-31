# 101 - Summary

- Result: `scripts/package.ps1` skips a `python` that fails with a text on stderr and tries `py -3`, also under Windows PowerShell 5.1.
- Merged into: dev. Version impact: Z.
- Last complete progress: commit `fb152a44`.

## The bug is real

CI run 52875736112, `windows-2025`, old probe: `powershell` stopped with `NativeCommandError` ("Python was not found"), `pwsh` built the
package. In 5.1 a line on stderr of a program is an error under `2>`, and `$ErrorActionPreference = 'Stop'` ends the script there.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-31 | function `Test-Python` with its own `$ErrorActionPreference` | the rest of the script still stops at every error |
| 2026-12-31 | the test compares the manifest (SHA-256 of every file), not the archive | `py -3` is another Python on the CI machine and packs other bytes |

## Tests

| Command | Result |
|---|---|
| C1, C2 `windows_package_skips_a_python_that_fails` (`powershell` and `pwsh`) | failed with the old probe, passes now |
| C3 `windows_package_without_python_stops` | pass |
| CI 52876651357 at `fb152a44`: all tests, on Linux with the emulators | green on Linux, Windows and macOS |

CI ran every test on exactly this commit, so there was no local full run.

## Test changes

None.
