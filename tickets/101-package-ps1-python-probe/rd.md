# 101 - package.ps1: Python probe stops the script under Windows PowerShell 5.1

- Status: in-progress
- Difficulty: easy (one probe loop in `scripts/package.ps1`; needs Windows PowerShell 5.1 to confirm)
- Task: none
- Requested by: Dennis's AI (found by cleanup 099, 2026-12-26)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/101-package-ps1-python-probe
- Merge into: dev
- Needs: none
- Related: 018, 099
- Decision: none
- Version impact: Z (bug fix)

## Goal

`scripts/package.ps1` documents the start with `powershell` (Windows
PowerShell 5.1). It sets `$ErrorActionPreference = 'Stop'` and probes
Python with `& python ... 2>$null`. In Windows PowerShell 5.1 a native
program's stderr line under `2>` becomes an error record; with `Stop` the
script ends there (assumed from the 5.1 rules, not yet seen on a machine).
The Microsoft Store alias `python.exe` writes to stderr and exits 9009. So
the probe would stop the script instead of trying `py -3` next. PowerShell 7
(CI, tests) is not affected.

## Requirements

- R1: Under Windows PowerShell 5.1 and PowerShell 7, a `python` that writes
  to stderr and fails is skipped, and the next candidate (`py -3`,
  `python3`) is tried.
- R2: Without any Python 3.8 or newer the script stops with
  `package: Python 3.8 or newer not found (python, py -3)`, as now.

## Edge cases and errors

- First confirm the stop on Windows PowerShell 5.1. If it does not stop,
  record the evidence and close the ticket as `failed` (no bug).
- A `python` older than 3.8 that prints nothing: skipped, as now.

## Affected areas

- `scripts/package.ps1`: Python probe loop.
- `cli/tests/package_windows.rs`: tests with a fake `python` on `PATH`.

## Out of scope

- `scripts/package.sh`, the package contents, `.github/` (protected).

## Decisions and assumptions

- 2026-12-26: found by reading (cleanup 099, finding P1); behaviour of 5.1
  `(assumed)`.
