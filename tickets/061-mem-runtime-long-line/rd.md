# 061 - Runtime memory report: cut over-long line is read as a report

- Status: in-progress
- Difficulty: easy (one flag in `Watch`, tests)
- Task: none
- Requested by: Henry (standing order, WORKFLOW.md "Cleanup ticket": bug found by 057)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/061-mem-runtime-long-line
- Merge into: dev
- Needs: none
- Related: 057 (finding F8), 022
- Decision: none
- Version impact: Z

## Goal

`Watch::feed` (`bridge/src/mem/runtime.rs`) keeps at most `LINE_MAX` (512)
bytes of a UART0 line and parses the kept part at the newline. The comment
says "longer output without a newline is not a report", but the cut part
is parsed: if the cut falls inside the last number
(`main_stack_min=2500` cut to `main_stack_min=25`), the run report shows a
wrong value. Happens when other output without a newline comes before the
`lohuwika-mem v1` line on the same line. Repro (057, scratch test): 395
bytes `x`, then the 119-byte line `lohuwika-mem v1 internal_free=1
internal_min=1 spiram_cfg=0 spiram_total=0 spiram_free=0 spiram_min=0
main_stack_min=2500` and `\n`: `last.main_stack_min` = 25.

## Requirements

- R1: A line longer than `LINE_MAX` bytes is no report (as the comment
  says); first and last report stay as before.
- R2: A report line up to `LINE_MAX` bytes is read as today.

## Edge cases and errors

- Line of exactly `LINE_MAX` bytes: report (assumed; record).
- Long line, then a valid line: the valid line counts.

## Affected areas

- `bridge/src/mem/runtime.rs` (unit tests there).

## Out of scope

- Line format `lohuwika-mem v1`, report texts and JSON.

## Decisions and assumptions

- 2026-12-14: found by review (057).
