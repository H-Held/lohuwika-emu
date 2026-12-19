# 059 - `mem`: link map region outside the chip windows hangs

- Status: in-progress
- Difficulty: easy (one loop in `split_regions`, tests)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 057)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/059-mem-map-region-hang
- Merge into: dev
- Needs: none
- Related: 057 (finding F7), 022
- Decision: none
- Version impact: Z

## Goal

`lohuwika-emu mem` reads a user link map (`--map <file>`). A `MEMORY` region
that starts outside every memory type of the chip and ends at the end of a
known region makes `split_regions` in `bridge/src/mem/layout.rs` loop
forever: the `else` branch ("zero size reservation") pushes a split but
does not change `origin` or `length`, so the loop never ends and memory
grows until the process is killed. Repro (057, scratch test): ESP32-S3,
regions `a 0x3FC88000 0x1000` and `b 0x30000000 0xFC89000`: killed (SIGKILL)
after more than 60 s. Rule: user input never hangs, never panics.

## Requirements

- R1: `mem` with such a link map ends within 1 s: exit 0 with the same
  numbers as `idf.py size` (esp-idf-size 2.4.0) for this map, or, if
  esp-idf-size refuses it, `EMU044` with an exact text. Decide and record.
- R2: A zero size reservation at the end of a known region (the case the
  branch is for) gives the same report as today.
- R3: Origin or length near `u64::MAX` in the map (sum overflows) gives
  `EMU044` or a correct report, no panic in debug builds, no wrong numbers
  in release builds.

## Edge cases and errors

- Region of length 0 outside every window: skipped, no hang.
- Region partly inside a window, rest outside: as esp-idf-size.

## Affected areas

- `bridge/src/mem/layout.rs`, maybe `bridge/src/mem/mapfile.rs` (R3),
  `cli/tests/esp32/mem.rs` or unit tests in `layout.rs`.

## Out of scope

- Other `mem` numbers, other error texts.

## Decisions and assumptions

- 2026-12-14: found by review (057); test with a timeout (unit test in a
  thread with `recv_timeout`, or the CLI test with a process timeout).
