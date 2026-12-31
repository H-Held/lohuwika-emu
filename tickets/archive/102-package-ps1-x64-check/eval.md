# 102 - package.ps1: x86_64 check on Windows ARM64 - Eval

## Setup

`pwsh` with `LOHUWIKA_EMU_PACKAGE_ANY_OS=1` (see
`cli/tests/package_windows.rs`); Windows x64.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | run `package.ps1` on X64 | package built, same contents as before |
| C2 | R2 | negative | architecture reported as Arm64 | exit 1, `package: only x86_64 is supported`, no archive |
| C3 | R2 | negative | C2 with the code before the fix | no stop (proof of the bug) |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test package_windows`

## Done when

- All checks and required tests pass.
