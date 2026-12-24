# 081 - Summary

## Result

Done. The STM32 targets find the Renode platform folder in this order, first
hit wins: `LOHUWIKA_EMU_RENODE_SCRIPTS`, `renode/` next to the `lohuwika-emu`
program, `renode/` in the working directory. A hit needs `lohuwika.resc` and
the `.repl` of the chip. No hit: `EMU091` `renode platform files not found;
searched: <folders>`, exit code 1, before Renode starts. Docs:
`cli/README.md` ("stm32f4, stm32g0", error table), `renode/README.md`.

## Decisions

- 2026-12-24: lookup after the program, version and firmware checks, so
  `EMU008`, `EMU020`, `EMU019` keep their order; still before the start (R3).
- 2026-12-24: env var set: `EMU091` lists only that folder, the only one
  searched (no fallback). C5 "first path = env path" holds.
- 2026-12-24: an empty env var counts as unset (an empty path is no folder).
- 2026-12-24: `EMU091` paths are absolute; a folder found twice is listed once.
- 2026-12-24: the Renode program (`downloads/renode/renode`) and
  `Renode.deps.json` are still found only in the working directory. Out of
  scope: ticket 018 changes these paths on its branch.

## Deviations

- C8: no general hygiene link check exists (only `radio_docs.rs`). One-off
  check: link `../cli/README.md` in `renode/README.md` exists; a temp copy
  with `../cli/NOPE.md` was reported broken.
- C4, C5, C6 are fast CLI tests (stand-in Renode, minimal ARM ELF).

## Rejected approaches

- `EMU091` with all three folders also when the env var is set (see Decisions).

## Tests

| Command | Summary line |
|---|---|
| `flock .../fullrun.lock cargo test --workspace --release --locked --no-fail-fast` on `1c2048c` | 35 test binaries, 653 passed, 0 failed, 7 ignored (existing `gap_` tests); `tests/stm32.rs`: `ok. 31 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu-bridge --lib renode` | `ok. 10 passed` |
| new test with the old lookup (`absolute(RENODE_DIR)`, temp edit) | fails: `EMU010: 'downloads/renode/renode' exited with code 0 before the handshake` (the bug of the ticket); `missing_platform_files_are_emu091_before_renode_starts` fails too |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check`, hygiene tests | pass |

New tests: 4 unit tests in `bridge/src/renode.rs`; 3 fast tests and
`speed_medium::platform_files_next_to_the_program_or_from_the_env_folder` in
`cli/tests/stm32.rs` (alone: 42.7 s, 71.7 s, 31.4 s, median 42.7 s, load 11
to 13). Under high load it and the existing blink tests can hit the 10 s
advance timeout (seen 2026-12-24 at load 13 and 32).

## Test changes

None. Helpers `handshake`, `check_blink` split off; expectations unchanged.

## Open points

- 018: package must ship `renode/` next to the program; the Renode program
  path is still relative to the working directory.

## Version impact

Z (bug fix, new error code `EMU091`).

Last complete `PROGRESS.md`: commit `1c2048c`.
