# 081 - Bug: Renode platform files found only in the working directory

- Status: in-progress
- Difficulty: medium (path lookup, package layout of 018, tests on 3 systems)
- Task: none
- Requested by: Henry
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/081-renode-scripts-lookup
- Merge into: dev
- Needs: none
- Related: 018 (prebuilt package, same finding in its check C3), 007 (STM32 targets)
- Decision: none
- Version impact: Z

## Goal

`bridge/src/renode.rs:33` uses `RENODE_DIR = "renode"`, resolved against the
working directory. The platform files (`lohuwika.resc`, `stm32f4.repl`,
`stm32g0.repl`, `*.cs`) are found only when the program runs from the
repository root. Windows test of emu#018 (Henry's PC, 2026-12-21, ticket branch
`fd55c66`): in a folder without the repository, `stm32f4` and `stm32g0` fail
with `error EMU010: '...\emulators\renode/renode.exe' exited with code 0 before
the handshake`. With a copy of `renode/` in the working directory both pass.
Full report on Henry's PC, not in the repository; summary above.

## Requirements

- R1: Lookup of the Renode platform folder in this order, first hit wins:
  1. env `LOHUWIKA_EMU_RENODE_SCRIPTS`
  2. `<folder of the lohuwika-emu program>/renode/`
  3. `renode/` in the working directory (today's behaviour)
- R2: A folder counts as hit only if it has `lohuwika.resc` and the `.repl` of
  the chosen chip.
- R3: No hit: `EMU091` `renode platform files not found; searched: <path 1>, <path 2>, <path 3>`,
  exit code as other start errors, before Renode is started.
- R4: `docs/` page of the STM32 targets lists the order.
- R5: Test from a temporary folder outside the repository with the program and
  a copied `renode/` next to it: `stm32f4` blink passes (Linux, in job `emulators`).

## Edge cases and errors

- Env var points to a missing folder: `EMU091` lists that path first; no fallback to 2 and 3 (explicit setting wins, no silent other files).
- Folder has `lohuwika.resc` but not `stm32g0.repl`: `EMU091` for `stm32g0`, `stm32f4` still works.

## Affected areas

- `bridge/src/renode.rs`, `bridge/src/error.rs`, tests in `bridge/tests/` and `cli/tests/stm32.rs`, docs

## Out of scope

- Package scripts of 018 (`package.ps1`, `package.sh` must copy `renode/` to `emulators/` or next to the program). That is part of 018 (board note for its lock holder).

## Decisions and assumptions

- 2026-12-21: env var wins without fallback (assumed, avoids silently using other files).
- 2026-12-21: code `EMU091` free on 2026-12-21; `EMU090` is reserved by 078 (assumed).
