# 056 - Summary

Merged: 2026-12-25 into `dev`. Version impact: Z.

## Result

Docs only (decision A). `docs/esp32-validation-runtime.md` has the subsection
`Instruction timing: error bounds` for `esp32` and `esp32s3`: 4 ns per
instruction of any kind (0.96 cycles at 240 MHz), test loop 805 us (`esp32`)
and 800 us (`esp32s3`) in the emulator, at least 833 us on the chip, not
modelled (taken branches, FPU, memory and flash wait states, cache misses),
no upper bound of the real time, not for cycle-level timing. Gap G8 stays
open; `gap_instruction_timing_is_cycle_accurate` stays `#[ignore]`. No change
of QEMU, `-icount shift=2` or golden times.

## Decisions

- 2026-12-21: Henry, decision A: error bounds only
  (`decisions/closed/2026-12-20-056-instruction-timing.md`).
- 2026-12-25: documented emulator values are 805 us and 800 us, not 808 us
  as in R1. Reason: C2 needs the documented value within +/- 2 us of the
  measurement. 3 runs gave the same values. 808 us is the 2026-12-13 value.
  The row of the section 5 table got the new values too ("was 808 us").

## Rejected approaches

- Options B and C (other time per instruction, cost per kind): Henry chose A.

## Tests

| Check | Result |
|---|---|
| C1 `grep -n -A20 "Instruction timing: error bounds"` | every R1 item with its number is there |
| C2 `T integer_wrap_float_double_and_instruction_time -- --nocapture` | 1 passed; `loop_us` esp32 805, esp32s3 800 (also on aab8c77); compare script ok |
| C2 negative: same script with 808 us documented for esp32s3 | FAIL detected |
| C3 `T gap_instruction_timing_is_cycle_accurate` | 0 passed; 1 ignored |
| C4 `git diff --exit-code origin/dev...HEAD -- qemu bridge cli/tests` | exit 0 |
| Link check of the changed docs (relative files, anchors) | ok; a copy with a broken anchor and file: both found |

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok (16, 3, 4, 1 passed) |
| `cargo test --workspace --release --locked --no-fail-fast` on aab8c77 | 727 passed, 0 failed, 12 ignored |

The compare and link scripts were local helpers, not committed. After
aab8c77 only `tickets/` changed. Not run here: Windows, macOS.

## Test changes

None.

## Open points

- G8 stays open: the emulator has no cycle-accurate timing. Options B or C
  of the decision would need a new ticket and Henry's decision on golden times.
- No measured upper bound of the chip time exists. A run on a real ESP32 and
  ESP32-S3 would give one.

## Last complete PROGRESS.md

Commit 1266d25.
