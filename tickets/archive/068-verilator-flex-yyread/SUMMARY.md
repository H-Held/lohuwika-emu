# 068 - fetch-verilator.sh: build fails with flex 2.7.20 (yyread defined twice) - Summary

- Result: done. `scripts/fetch-verilator.sh` adds its `yyread()` only when
  `FlexLexer.h` declares it and `${LEX:-flex} -+ -t` does not generate
  `yyFlexLexer::yyread(char`. Verilator 5.054 builds with flex 2.7.20 again.
- Merged into: `dev`
- Version impact: Z
- Last complete `PROGRESS.md`: `6fb329a`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-24 | Probe runs `${LEX:-flex}` | Verilator's configure uses `LEX` when set, else `flex` from `PATH` |
| 2026-12-24 | Script test in `tools/hygiene/tests/fetch_verilator.rs`: real script in a temporary folder with fake `scripts/fetch.sh`, archive, `flex`, `CXX`, `autoconf` (fails, so the run stops with `FETCH005` after the patch step) | fast, no network; the CI test job has no `downloads/verilator` and no `FlexLexer.h` |
| 2026-12-24 | C1 and the rtl test used a Verilator built in this worktree, with an own empty `downloads/rtl-cache` | the shared Verilator stays untouched; an empty cache makes the rtl test verilate with the new build |

## Rejected approaches

- Test with the real source archive: missing in the CI test job.

## Eval checks

| # | Result |
|---|---|
| C1 | pass: flex 2.7.20 (Arch Linux), install deleted, exit 0, `Verilator 5.054 2026-11-01`, no patch appended. Base (`dev` script): exit 1, `FETCH005`, redefinition of `V3LexerBase::yyread` |
| C2 | pass: CI run 51675576386 on `6fb329a`, job "Emulators" (ubuntu-24.04, apt flex 2.6.4): Verilator cache missed (key hashes the script), "RTL build (Verilator)" built it in 4 min 40 s, rtl tests passed. Also locally with flex 2.6.4 built from source first in `PATH`: exit 0, no patch |
| C3 | pass: `adds_yyread_when_header_declares_it_and_flex_does_not_generate_it` |

## Tests

| Command | Result |
|---|---|
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml --test fetch_verilator` | 4 passed; with the `dev` script 2 passed, 2 failed (`no_yyread_when_flex_generates_it`, `probe_uses_lex_when_set`) |
| `cargo test --release --locked -p lohuwika-emu --test rtl` (new Verilator, empty cache) | 14 passed, 0 failed |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check`, `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | pass |
| `cargo test --workspace --release --locked --no-fail-fast` on `6fb329a` (all time classes) | 649 passed, 0 failed, 7 ignored |
| same on `d116588` (`dev` merged in: 081, 053, 078, 052, 083, 009; shared QEMU with 0018, 0019) | 694 passed, 0 failed, 2 ignored |

## Test changes

None. New tests only.

## Open points

- The header probe uses the compiler's default include path. Verilator's
  configure adds `<flex prefix>/include`. A flex outside `/usr` with another
  header could make them differ. Not seen; not changed (outside R1).
- Windows and macOS: the script is Linux only; not run.
