# 083 - Progress

Updated: 2026-12-25 01:05 UTC

## State

Base commit: `dev` `361a4a6`. Review, refactor, benchmark and test cleanup
done. Findings F1 to F17 with file, kind and result:
`docs/reviews/2026-12-25-083-cleanup.md`. 6 fixed (F1, F2, F6, F7, F9, F13),
4 bugs in tickets 084 (F3, F4, F5) and 085 (F11), 7 kept. Tickets 084 and
085 are on `dev` in `e68e121`.

## Next step

Merge `dev`, full run under `hold.sh`, archive, merge into `dev`.

## Decisions and assumptions

- 2026-12-25: files in `Affected areas` of locked tickets (009, 018, 052, 063,
  068, 079) and files changed on their branches count as locked. They are read
  only and listed as skipped.
- 2026-12-25: the report goes to `docs/reviews/` although `docs/` is in the
  areas of 009 and 018. Same as cleanup 076: a new file, no conflict.
- 2026-12-25: no `CHANGELOG.md` entry. The file is locked (009, 018, 052, 063,
  068), and the version impact is none. Same as cleanup 076.
- 2026-12-25: no performance change. Matrix parse is the same before and
  after (median 1135.5 and 1135.4 ms per 500 pairs, load 6 to 9), and only
  tests load the matrix.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | ok |
| `cargo test --release --locked -p lohuwika-emu-bridge --test matrix --test radio_docs` | `ok. 17 passed`, `ok. 9 passed` |
| `cargo test --release --locked -p lohuwika-emu-bridge --lib -- matrix qemu_reference` | `ok. 6 passed` |
| `cargo test --release --locked -p lohuwika-emu --test stm32 -- emu091 platform_files` | `ok. 4 passed` (load 7.6) |

## Test changes

None. Helpers moved (`bridge/tests/links/mod.rs`, `scripts_command`),
asserts unchanged.

## Open problems

None.
