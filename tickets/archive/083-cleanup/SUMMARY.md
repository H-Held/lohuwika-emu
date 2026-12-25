# 083 - Summary

Merged: 2026-12-25 into `dev`. Version impact: none.

## Result

Review of 077, 082, 081, 053, 078. Findings with file, kind and result:
[docs/reviews/2026-12-25-083-cleanup.md](../../../docs/reviews/2026-12-25-083-cleanup.md).
17 findings: 6 fixed (F1, F2, F6, F7, F9, F13), 4 bugs in 2 new tickets
(F3, F4, F5: [084](../../084-matrix-number-checks/rd.md); F11:
[085](../../085-module-pads-without-pin/rd.md)), 7 kept with reason. No
behaviour change.

## Decisions

- 2026-12-25: files in `Affected areas` of locked tickets (009, 018, 052,
  063, 068, 079) and files changed on their branches count as locked.
- 2026-12-25: report in `docs/reviews/` and no `CHANGELOG.md` entry, as in
  cleanup 076: `docs/` and `CHANGELOG.md` are locked, version impact none.
- 2026-12-25: no performance change. Matrix parse: median 1135.5 ms before,
  1135.4 ms after per 500 file pairs (load 6 to 9); only tests load it.
- 2026-12-25: one full-run test timed out under load (see Tests). It passed
  alone on the same commit. Not related: this cleanup does not touch ESP32
  code or tests.

## Rejected approaches

- Generic array reader for `Cx::ints` and `Cx::strings` (F8): less clear.

## Tests

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok; `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on dd36d38 (load 2.6 up to 11) | 36 binaries: 684 passed, 1 failed, 2 ignored; failed: `validation_runtime::speed_slow::nvs_rewrites_and_sector_erases_keep_working` (`Timeout during advance`) |
| same test alone on dd36d38 (load 3.7 to 2.0) | `ok. 1 passed; 0 failed` (302.7 s) |
| `cargo test --release --locked -p lohuwika-emu-bridge --test matrix --test radio_docs` | `ok. 17 passed`, `ok. 9 passed` |
| `cargo test --release --locked -p lohuwika-emu --test stm32 -- emu091 platform_files` | `ok. 4 passed` |

After dd36d38 only `tickets/` changed. Not run here: Windows, macOS.

## Test changes

None. Helpers moved (`bridge/tests/links/mod.rs`, `scripts_command` in
`cli/tests/stm32.rs`), asserts unchanged, no test merged or removed.

## Skipped files

Locked by 009, 018, 052, 063, 068, 079: list in the report, for the next
cleanup. 052 merged during this ticket; its files stay on the list.

## Open points

- 084, 085 (bugs above).
- The NVS speed_slow test can hit the advance timeout at load near 11.

## Last complete PROGRESS.md

Commit df10809.
