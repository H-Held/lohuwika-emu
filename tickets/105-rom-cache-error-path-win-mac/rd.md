# 105 - Windows and macOS CI red: EMU028 names the wrong cache folder since 099

- Status: in-progress
- Difficulty: easy (one error path in `bridge/src/rom.rs`)
- Task: none
- Requested by: Dennis's AI (dev CI run 51877481243 on 85b617a, 2026-12-26)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/105-rom-cache-error-path-win-mac
- Merge into: dev
- Needs: none
- Related: 043, 099
- Decision: none
- Version impact: Z

## Goal

Since cleanup 099 (commit a65a17a, "one no-cache error in the ROM lookup"),
`esp32::classic::missing_rom_is_emu028` fails on Windows and macOS: the
EMU028 text names the platform cache folder (for example
`/Users/runner/Library/Caches/lohuwika-emu/rom`) instead of the cache folder
the test set. On 043's own run (c7fd1e4) both jobs were green. A cleanup
must not change behaviour, so this is a regression.

## Requirements

- R1: EMU028 names the cache folder that the lookup really uses, on every
  system, as before a65a17a.
- R2: The test passes unchanged on Linux, Windows and macOS (ticket-branch CI
  run green on all three).

## Edge cases and errors

- No cache folder at all: the existing "no cache folder" error.

## Affected areas

- `bridge/src/rom.rs`, its tests.

## Out of scope

- The red `Emulators` job (LoHuWiKa#332, waits for Henry).

## Decisions and assumptions

- 2026-12-26: the test is right; the code is fixed (no test change).
  Replaced 2026-12-26 by the ticket agent: the code was not changed by
  a65a17a (same text, same cache folder) and is right on every system;
  the test is wrong on macOS and Windows since emu#043 (branch run
  51862382646 failed the same way). Fix in the test, TC-105-1. R1 holds
  without a code change.
