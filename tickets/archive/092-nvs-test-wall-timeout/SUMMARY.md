# 092 - Summary

Merged: 2026-12-25 into `dev`. Version impact: none (test code only).

## Result

`nvs_rewrites_and_sector_erases_keep_working` waits up to 60 s wall clock
per 20 ms `advance` step instead of 10 s. Before, it failed with `Timeout
during advance` in full runs at load about 11 (4 runs on 2026-12-24 and
2026-12-25), and passed alone. `Run` in `cli/tests/esp32/validation_runtime.rs`
has a field `step_wall` (default `STEP`, 10 s). Only this test sets
`NVS_STEP_WALL`. The timeout text names the limit.

## Decisions

- 2026-12-25: The wall-clock limit is test infrastructure, not a chip or
  acceptance limit, so no decision by Henry. It is still recorded as a test
  change (TC-092-1).
- 2026-12-25: Only this test gets the longer limit. Other tests keep 10 s,
  so a hang there is found as fast as before.
- 2026-12-25: 60 s: up to 6.7 s per step measured at load 7 (358 steps over
  300 ms, test 503 s). 60 s gives a margin of about 9.
- Input from 080: NVS and flash work runs about 15 times slower on the ESP32
  model than on the ESP32-S3 model. Not changed here (out of scope).

## Tests

| Check | Result |
|---|---|
| C1: the test with 8 busy loops (`nice -n 19`), load 5.7 to 13.95 | `ok. 1 passed` in 780.16 s |
| C2: counts 2000 and 300 and all `assert_eq!` | unchanged |
| C3: `step_over_the_wall_limit_fails_with_timeout` (1 ms limit) | panics with `Timeout during advance (wall limit 1ms)`, 2.86 s |
| `cargo fmt --check`, clippy `-D warnings`, `cargo deny check`, hygiene | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on 0dfcae3 | 727 passed, 0 failed, 12 ignored |

C1 used `nice -n 19` busy loops, so they slowed the test less than normal
load would. After 0dfcae3 only `tickets/` changed. Not run: Windows, macOS.

## Test changes

- TC-092-1: wall wait per step 10 s to 60 s, only in this test. Details:
  `docs/TEST_CHANGES.md`.

## Open points

- The ESP32 NVS speed under QEMU (see 080's SUMMARY.md).

## Last complete PROGRESS.md

Commit 1445821.
