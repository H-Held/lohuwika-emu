# 106 - Summary

- Result: review of 094, 101 to 105 and 074:
  [docs/reviews/2026-12-31-106-cleanup.md](../../../docs/reviews/2026-12-31-106-cleanup.md). 21 findings: 5 fixed, 1 bug in the new
  ticket [107](../../107-esp32-rtc-io-core-reset/rd.md), 15 kept with reason. No behaviour change.
- Merged into: dev. Version impact: none (CHANGELOG entry Z, as cleanup 099).
- Last complete `PROGRESS.md`: commit `aa1bf163`.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-31 | QEMU patches, `scripts/build-qemu.sh` and firmware unchanged | a rebuild for cleanup alone is not worth it (as 099) |
| 2026-12-31 | no optimisation, no benchmark | nothing slow found in the reviewed code |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` at `aa1bf163` (Linux, local) | 840 passed, 0 failed, 8 ignored |
| CI 52923900324 at `aa1bf163` | Linux, Windows, macOS, emulators (with esp32-demo of LoHuWiKa dev), cargo deny: success; package jobs skipped |

eval.md: C1 findings table in the review. C2 every changed file has a finding. C4 no error text changed. C5 bug only in 107. C6, C7 no
test merged or removed, no expected value changed. C8 no other ticket locked.

## Test changes

None.

## Open points

- Missing tests: K10 of this review; K6, K11, K14, K17, K26 of cleanup 099; Q7 to Q15 of cleanup 096.
- Skipped files for the next cleanup: none.
