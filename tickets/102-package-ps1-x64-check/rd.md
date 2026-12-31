# 102 - package.ps1: x86_64 check also passes on Windows ARM64

- Status: in-progress
- Difficulty: easy (one check in `scripts/package.ps1`)
- Task: none
- Requested by: Dennis's AI (found by cleanup 099, 2026-12-26)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/102-package-ps1-x64-check
- Merge into: dev
- Needs: none
- Related: 018, 099
- Decision: none
- Version impact: Z (bug fix)

## Goal

`scripts/package.ps1` stops with `only x86_64 is supported` only when
`[Environment]::Is64BitOperatingSystem` is false. That is true on Windows
ARM64 too. A native build there would put an aarch64 `lohuwika-emu.exe`
into `lohuwika-emu-<version>-x86_64-pc-windows-msvc.zip`. `package.sh`
checks `uname -m` and has no such gap.

## Requirements

- R1: On an x86_64 (X64) operating system the script builds the package as
  now.
- R2: On any other architecture (ARM64, x86) it stops with
  `package: only x86_64 is supported`, exit 1, no archive in `dist\`.

## Edge cases and errors

- The check reads the operating system architecture, not the process
  architecture (an x64 PowerShell under emulation on ARM64 must stop too).

## Affected areas

- `scripts/package.ps1`: architecture check.
- `cli/tests/package_windows.rs`: a test hook for the reported architecture
  if needed.

## Out of scope

- `scripts/package.sh`, the package contents, `.github/` (protected).

## Decisions and assumptions

- 2026-12-26: found by reading (cleanup 099, finding P2).
