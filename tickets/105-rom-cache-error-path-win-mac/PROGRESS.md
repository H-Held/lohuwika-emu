# 105 - Progress

Updated: 2026-12-26 09:40 UTC

## State

Test fixed (TC-105-1), no code change. Base `dev` `fef8e5e`.

## Next step

Push, CI run on Linux, Windows, macOS; full run under the lock; merge.

## Decisions and assumptions

- 2026-12-26: the cause is the test of emu#043, not a65a17a. Evidence: 043's
  branch run 51862382646 (2026-12-25 23:12 UTC, before 099) failed
  `classic::missing_rom_is_emu028` on macOS with the same text. a65a17a only
  shares one closure (`no_cache`); the cache folder comes from
  `paths::cache_dir`, which reads `XDG_CACHE_HOME` only on Linux. The "green"
  run c7fd1e4 is the lock commit of 043, before the test existed.
- 2026-12-26: fix in the test, not the code: making the code read
  `XDG_CACHE_HOME` on macOS and Windows would change the cache folder of
  users (behaviour change).

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- classic::missing` | `ok. 3 passed; 0 failed` |
| same with a wrong folder in `paths::cache_dir` (temp copy) | `FAILED. 0 passed; 1 failed` (as wanted) |

## Test changes

- TC-105-1: see `docs/TEST_CHANGES.md`.
- TC-105-2: `bridge/tests/rom.rs` expected `cache/rom`; Windows has `cache\rom` (CI run 51926479037). Found after TC-105-1 made the earlier failure go away? No: `bridge` tests run before `cli`, so this one failed on Windows since emu#043 too.

## Open problems

None.
