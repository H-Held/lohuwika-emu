# 093 - Summary

Merged: 2026-12-25 into `dev`. Version impact: none.

## Result

Review of 009, 068, 063, 079, 084. Findings with file, kind and result:
[docs/reviews/2026-12-25-093-cleanup.md](../../../docs/reviews/2026-12-25-093-cleanup.md).
16 findings: 4 fixed (F1, F2 in `bridge/src/protocol/endpoint.rs`, F3 in
`cli/src/commands.rs`, F11 in `tools/hygiene/tests/fetch_verilator.rs`),
12 kept with reason. No bug found, so no new ticket. No behaviour change.

## Decisions

- 2026-12-25: files in `Affected areas` of locked tickets (018, 056, 070,
  073, 080, 085, 092) and files changed on their branches count as locked.
- 2026-12-25: F4, F5, F6 (`cli/tests/esp32/matrix.rs`) and F10
  (`cli/tests/esp32/sleep.rs`) were done, then reverted before the full
  run. Reason: 086 and 087 (05:01, 05:27 UTC) and 091 (02:47 UTC) locked
  these files while this ticket ran. They stay for the next cleanup.
- 2026-12-25: report in `docs/reviews/` and no `CHANGELOG.md` entry, as in
  cleanups 076 and 083: `CHANGELOG.md` was locked, version impact none.
- 2026-12-25: no performance change. Endpoint `pwm` output (F1, F2): median
  61.0 ms before and 62.7 ms after (7 runs each), then 70.2 ms and 70.8 ms
  (9 runs each). Base and new ran in turns at load 5.4 to 5.8. Same message
  counts before and after.
- 2026-12-25: firmware `lohuwika_matrix.c` not changed (F12). The CI cache
  key does not hash `examples/components/`.

## Rejected approaches

- None.

## Tests

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok; `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | 24 passed, 0 failed |
| `cargo test --workspace --release --locked --no-fail-fast` on d4493eb (`dev` 1b827d2 merged in, 06:19 to 06:43 UTC, load up to 23; shared QEMU and simavr already swapped to the 073 and 070 builds) | exit 0; 37 binaries: 744 passed, 0 failed, 12 ignored |
| before the merge: `-p lohuwika-emu-bridge`; `-p lohuwika-emu --test cli --test trace --test avr --test rtl`; `--test esp32 -- matrix sleep` | all ok; 12, 15, 41, 14 passed; `ok. 21 passed; 0 failed; 10 ignored` |

After d4493eb only `tickets/` changed. Not run here: Windows, macOS.

## Test changes

None. One helper constant in `fetch_verilator.rs`; asserts unchanged, no
test merged or removed.

## Skipped files

Locked by 018, 056, 070, 073, 080, 085, 092, and later by 086, 087, 091:
list in the report, for the next cleanup.

## Open points

- F4, F5, F6, F10, F12, F16: for the next cleanup.

## Last complete PROGRESS.md

Commit d4493eb.
