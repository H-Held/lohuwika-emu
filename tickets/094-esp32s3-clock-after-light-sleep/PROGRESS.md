# 094 - Progress

Updated: 2026-12-25 08:20 UTC

## State

Started. Own QEMU build in the worktree (patches 0001 to 0023).

## Next step

New QEMU patch: `SYSTEM_SYSCLK_CONF` and `SYSTEM_CPU_PER_CONF` read the
values the firmware wrote. Then a test on the `power` messages of the first
light sleep.

## Decisions and assumptions

- 2026-12-25: fix R2 by read-back of the written fields, as on the chip.
  ESP-IDF reads both registers in `rtc_clk_cpu_freq_get_config()` and
  `rtc_clk_cpu_freq_set_config()`.

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
