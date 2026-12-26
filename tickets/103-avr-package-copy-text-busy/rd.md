# 103 - AVR package tests: "Text file busy" when two copies start at once

- Status: in-progress
- Difficulty: easy (test helper in `cli/tests/avr.rs`)
- Task: none
- Requested by: Dennis's AI (found by cleanup 099, 2026-12-26)
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/103-avr-package-copy-text-busy
- Merge into: dev
- Needs: none
- Related: 018, 099
- Decision: none
- Version impact: none

## Goal

In the full run of cleanup 099 (2026-12-26, load about 9) both tests of
`cli/tests/avr.rs` that start a copy of the program failed at `.output()`
with `Os { code: 26, kind: ExecutableFileBusy, message: "Text file busy" }`:
`package_layout_is_found_from_any_directory` (line 253) and
`list_targets_names_missing_rtl_programs` (line 291). Alone both pass.
Cause (assumed, known Linux race): `package_copy` writes the copy with
`fs::copy` while another test thread forks a child; the child holds the
write descriptor until its `exec`, so `exec` of the copy fails with
`ETXTBSY`. The product is not affected; the tests are flaky.

## Requirements

- R1: Both tests pass in parallel with the other tests of `avr.rs`, also
  under load (for example 20 runs of `--test avr` in a row).
- R2: The tests still fail when the package lookup is broken (for example
  `paths::resolve` returns the `downloads/` path): same assertions.

## Edge cases and errors

- A retry on `ETXTBSY` only, a few times with a short wait, is allowed in
  the test helper; other errors still fail at once.

## Affected areas

- `cli/tests/avr.rs`: `package_copy` and its callers.

## Out of scope

- Expected values of the two tests. Product code.

## Decisions and assumptions

- 2026-12-26: cause from the error code and the test code; not proven with
  a trace `(assumed)`.
