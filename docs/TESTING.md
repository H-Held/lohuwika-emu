# Testing

Rules and time classes: [WORKFLOW.md](WORKFLOW.md#tests). Run commands from the
repository root. They apply as soon as the branch contains the Cargo workspace
(`Cargo.toml`).

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --release --locked
cargo deny check
```

Fast: `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow`

No workspace on the branch: no code tests exist. Run the checks in `eval.md`.

## Set a time class

- Put the test into a module `speed_medium` or `speed_slow`. Fast tests: normal.
- Measure first: release build, median of 3 runs. Note the times in
  `PROGRESS.md`. A wrong class is test manipulation.

## New chips

A new chip counts as supported only with a matrix file `bridge/data/matrix/<chip>.toml` and green emu#079 and emu#080 tests for it.
The matrix lists what the real chip can do, with a source per entry. Format
and rules: [chip-matrix.md](chip-matrix.md).

- Files: `cargo test --release -p lohuwika-emu-bridge --test matrix`.
- Target against matrix: `target_agrees_with_the_matrix` in
  `bridge/src/qemu_reference.rs`.
