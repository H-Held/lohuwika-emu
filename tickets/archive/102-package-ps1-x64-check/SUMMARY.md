# 102 - Summary

- Result: `scripts/package.ps1` stops on Windows ARM64 with `package: only x86_64 is supported`, also in an x64 PowerShell.
- Merged into: dev. Version impact: Z.
- Last complete progress: commit `fb152a44`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-31 | `PROCESSOR_ARCHITECTURE` of the machine, `OSArchitecture` only without it | old .NET versions report x64 to an x64 program on ARM64 |
| 2026-12-31 | `LOHUWIKA_EMU_PACKAGE_ARCH` as hook for the tests, like `LOHUWIKA_EMU_PACKAGE_ANY_OS` | no ARM64 machine with Windows in CI |

## Tests

| Command | Result |
|---|---|
| C2, C3 `windows_package_refuses_other_architectures` | failed with the old script on Linux, macOS and Windows (CI run 52871172677), passes now |
| C1: the other tests of `package_windows` | pass |
| CI 52876651357 at `fb152a44`: all tests, on Linux with the emulators | green on Linux, Windows and macOS |

CI ran every test on exactly this commit, so there was no local full run. A real Windows ARM64 machine was not tried.

## Test changes

None.
