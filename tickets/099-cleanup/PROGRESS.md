# 099 - Progress

Updated: 2026-12-26 00:50 UTC

## State

Review and refactor done. Findings with file, kind and result:
`docs/reviews/2026-12-26-099-cleanup.md` (47 findings: 11 fixed, 2 bugs in
new tickets 101 and 102, 34 kept with reason). Base: `dev` `b9d7d48`.
Reviewed merges: `d332702` (090), `b1967d1` (098), `40e3123` (097),
`50108af` (018), `5169844` (043).

## Next step

Full run under the shared lock, then merge.

## Decisions and assumptions

- 2026-12-26: no locked ticket on `dev` besides 099, so no file is skipped
  under R5.
- 2026-12-26: `git diff --stat 40e3123 origin/dev -- qemu/ bridge/include/
  scripts/build-qemu.sh` is not empty: `qemu/README.md` (one line) and
  `scripts/build-qemu.sh` (018: Windows cross build, fewer configure
  features). No patch, hook or header changed, so the shared QEMU (built
  from `40e3123`) has the same models. Full run with it.
- 2026-12-26: QEMU patches and example firmware not changed (rebuild of
  the shared downloads for cleanup alone).
- 2026-12-26: `CHANGELOG.md` entry (Z), as cleanups 029 to 065.
- 2026-12-26: no optimisation done, so no benchmark.

## Rejected approaches

- Merging the four `the_*_cells_of_08x_run` loops of `matrix.rs` now: the
  loops are described in TC-089-2 and TC-090-2.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --test rom` | `ok. 19 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu-bridge --lib` | `ok. 144 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu --test package` | `ok. 11 passed; 0 failed` |
| `... --test package_windows` (with `pwsh` 7.4.6) | `ok. 5 passed; 0 failed` (55.8 s) |
| `... --test esp32 -- --skip speed_medium --skip speed_slow` | `ok. 38 passed; 0 failed` |
| `cargo clippy -p lohuwika-emu -p lohuwika-emu-bridge --all-targets -- -D warnings` | clean |

## Test changes

None.

## Open problems

None.
