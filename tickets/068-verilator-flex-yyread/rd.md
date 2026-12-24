# 068 - fetch-verilator.sh: build fails with flex 2.7.20 (yyread defined twice)

- Status: in-progress
- Difficulty: easy (one condition in one script)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 065)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/068-verilator-flex-yyread
- Merge into: dev
- Needs: none
- Related: 018 (same folder `scripts/`, merge early), 008, 065 (finding F15)
- Decision: none
- Version impact: Z

## Goal

`sh scripts/fetch-verilator.sh` on Arch Linux with flex 2.7.20 ends with
`FETCH005`: `V3ParseLex.cpp: redefinition of V3LexerBase::yyread`. The script
adds its own `yyread()` when `FlexLexer.h` declares one. flex 2.7.20 also
writes the definition into the generated lexer, so there are two.

## Requirements

- R1: The script adds `yyread()` only when the header declares it and the
  installed flex does not generate it.
- R2: Systems that work today still build.

## Edge cases and errors

- flex whose header declares `yyread()` and that does not generate it: patch
  still added.

## Affected areas

- `scripts/fetch-verilator.sh`.

## Out of scope

- Verilator version, other scripts.

## Decisions and assumptions

- 2026-12-19: found by 065. Possible check:
  `printf '%%%%\n' | flex -+ -t | grep 'yyFlexLexer::yyread(char'`.
