# 081 - Renode platform files lookup - Eval

## Setup

```sh
cargo build --release --locked
```

Linux with Renode as in job `emulators` for C5, C6.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `LOHUWIKA_EMU_RENODE_SCRIPTS=<copy of renode/>` from a temp folder, `serve stm32f4` | handshake, blink edges at 500 ms |
| C2 | R1 | positive | program copied to temp folder with `renode/` next to it, cwd elsewhere | handshake |
| C3 | R1 | positive | from repository root without env | handshake (old behaviour kept) |
| C4 | R2, R3 | negative | temp folder, no `renode/` anywhere | `EMU091 renode platform files not found; searched: ` with 3 paths, Renode not started |
| C5 | edge | negative | env var to missing folder, `renode/` in cwd present | `EMU091`, first path = env path; cwd folder not used |
| C6 | R2 | negative | folder without `stm32g0.repl` | `EMU091` for `stm32g0`; `stm32f4` passes |
| C7 | R4 | positive | docs page | order listed |
| C8 | R4 | negative | hygiene link check with broken link in temp copy | fails |
| C9 | R5 | positive | new test in `cli/tests/stm32.rs` module `speed_medium` | passes in job `emulators` |
| C10 | R5 | negative | same test with `renode/` removed from temp folder | fails with `EMU091` (test really uses the lookup) |

## Required tests

- `cargo test --release -p lohuwika-emu --test stm32 -- speed_medium` and all fast tests.

## Done when

- All checks pass.
