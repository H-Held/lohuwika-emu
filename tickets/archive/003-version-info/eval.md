# 003 - Version info for compatibility checks - Eval

## Setup

Rust 1.100.0. `cargo build --release --locked`. CLI:
`target/release/lohuwika-emu`. JSON check with `python3 -c 'import json,sys;
json.loads(sys.stdin.read())'` or `jq .`. Temp copies of the repo are removed
afterwards.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `lohuwika-emu --version --json \| jq .` | exit 0; one line; keys in order `name`, `version`, `protocol`; `protocol.min` and `.max` are integers; `version` equals `lohuwika-emu --version` |
| C2 | R1 | negative | `cargo test -p lohuwika-emu --release --locked --test cli version_json_rejects` (output write fails, closed stdout) | `error EMU007: cannot write output: ...`, exit 1, no panic |
| C3 | R2 | positive | `lohuwika-emu --version`; `lohuwika-emu --help` | `lohuwika-emu <X.Y.Z>` exactly; help contains `--version [--json]` |
| C4 | R2 | negative | `lohuwika-emu --version --yaml` | exit 2; stderr `error EMU006: unexpected argument '--yaml'; see 'lohuwika-emu --help'`; stdout empty |
| C5 | R3 | positive | `lohuwika-emu --version --json` twice | identical output (deterministic) |
| C6 | R3 | negative | `lohuwika-emu --json`; `lohuwika-emu --json --version`; `lohuwika-emu --version --json x` | exit 2 each; `error EMU006: unknown command '--json'; see 'lohuwika-emu --help'` (twice) and `error EMU006: unexpected argument 'x'; see 'lohuwika-emu --help'`; stdout empty |
| C7 | R4 | positive | `grep -rn "PROTOCOL_MIN" bridge cli` | defined once in `bridge/src/version.rs`, used by CLI; no other literal protocol number in code |
| C8 | R4 | negative | temp copy: set `PROTOCOL_MIN` above `PROTOCOL_MAX`, `cargo build` | build fails with the const assertion message |
| C9 | R5 | positive | `cargo test --workspace --release --locked readme_table` | pass |
| C10 | R5 | negative | temp copy: change the protocol cell in `README.md`, run the test | fails with `README compatibility table says '<table>', code says '<code>'` |
| C11 | R6 | positive | read `cli/README.md` | JSON example equals output of C1 (test or diff) |
| C12 | R6 | negative | temp copy: rename key `version` to `ver` in code | the contract test fails naming the key |
| C13 | all | positive | `cargo fmt --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo deny check` | exit 0 |
| C14 | all | negative | temp copy: change one expected value in a test | that test fails on its assertion |

## Required tests

- all

## Done when

- All checks and required tests pass.
