# 092 - Progress

## State

Fix and negative test done. C1 (load) runs.

## Decisions and assumptions

- 2026-12-25: `Run` gets a field `step_wall` (default `STEP`, 10 s). Only the
  NVS test sets 60 s (`NVS_STEP_WALL`). Other tests keep 10 s, so a hang
  there is found as before.
- 2026-12-25: 60 s: measured up to 6.7 s per 20 ms step at load 7 (358 steps
  over 300 ms, test 503 s). At load 11 the 10 s were too short. 60 s leaves a
  margin of about 9 and still ends a hung step.
- 2026-12-25: The panic text names the limit:
  `Timeout during advance (wall limit 60s)`.

## Test changes

- TC-092-1: see `docs/TEST_CHANGES.md`.

## Tests

- `step_over_the_wall_limit_fails_with_timeout` (C3, R2): passes (2.86 s).
- C1 (R1): the NVS test with 8 busy loops (`nice -n 19`, so other agents were
  not slowed) on 69db914: `ok. 1 passed` in 780.16 s, load 5.7 at the start,
  13.95 at the end.
- C2: counts 2000 and 300 and all `assert_eq!` unchanged (`git diff`).
