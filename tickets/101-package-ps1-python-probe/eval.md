# 101 - package.ps1: Python probe under Windows PowerShell 5.1 - Eval

## Setup

Windows with Windows PowerShell 5.1 and `pwsh`; on Linux `pwsh` with
`LOHUWIKA_EMU_PACKAGE_ANY_OS=1` (see `cli/tests/package_windows.rs`).

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | fake `python` first on `PATH` (writes a line to stderr, exits 9009), a working `py`; run `package.ps1` with `powershell` and with `pwsh` | package built, same contents as without the fake |
| C2 | R1 | negative | same with the code before the fix, `powershell` | script stops in the probe (proof of the bug), or ticket closed as `failed` with that evidence |
| C3 | R2 | negative | no Python on `PATH` | exit 1, `package: Python 3.8 or newer not found (python, py -3)`, no archive in `dist\` |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test package_windows`

## Done when

- All checks and required tests pass.
