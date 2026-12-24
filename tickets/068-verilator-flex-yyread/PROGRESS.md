# 068 - Progress

Updated: 2026-12-24 22:10 UTC

## State

Fix and test committed (`b2ab11a`). Base reproduced: unchanged script with
flex 2.7.20 ends with `FETCH005`, `redefinition of V3LexerBase::yyread`. C1
passes. C2 runs with flex 2.6.4 built from source (first in `PATH`). Worktree
uses its own `downloads/verilator` and `downloads/rtl-cache`.

## Next step

C2 result, rtl test, checks, full run, merge.

## Decisions and assumptions

- 2026-12-24: the probe runs `${LEX:-flex}`, because Verilator's configure
  uses `LEX` when set, else `flex` from `PATH`.

- 2026-12-24: script test in `tools/hygiene/tests/fetch_verilator.rs` runs the
  real script with fake `scripts/fetch.sh`, archive, `flex`, `CXX` and
  `autoconf`. Reason: fast, no network, no system flex needed (CI test job).

## Rejected approaches

- Test with the real archive: the CI test job has no `downloads/verilator`.

## Tests

| Command | Result (summary line) |
|---|---|
| base: `sh scripts/fetch-verilator.sh` (dev script, flex 2.7.20) | exit 1, `FETCH005`, `Redefinition von int V3LexerBase::yyread` |
| C1: same with fix | exit 0, `Verilator 5.054 2026-11-01`, no patch appended |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml --test fetch_verilator` | `4 passed`; with the dev script: `2 passed; 2 failed` |

## Test changes

None.

## Open problems
