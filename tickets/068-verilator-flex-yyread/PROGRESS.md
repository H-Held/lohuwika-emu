# 068 - Progress

Updated: 2026-12-24 21:50 UTC

## State

Started. Worktree uses its own `downloads/verilator` and `downloads/rtl-cache`
(the shared Verilator stays untouched). Base build with flex 2.7.20 runs to
confirm `FETCH005`.

## Next step

Change the condition in `scripts/fetch-verilator.sh`: add `yyread()` only when
the header declares it and `flex -+ -t` does not generate it. Add a script
test in `tools/hygiene/tests/` with a fake `flex`, a fake compiler and a fake
`scripts/fetch.sh` in a temporary folder.

## Decisions and assumptions

- 2026-12-24: the probe runs `${LEX:-flex}`, because Verilator's configure
  uses `LEX` when set, else `flex` from `PATH`.

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
