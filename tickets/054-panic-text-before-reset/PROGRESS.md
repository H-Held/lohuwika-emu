# 054 - Progress

Updated: 2026-12-19 16:50 UTC

## State

Core function `lohuwika_emu_core_reset`, QEMU patch `0017`, tests and docs
done. Full run pending.

## Next step

Full run, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-19: the core sends the waiting bytes itself while the CPU thread
  waits in the reset request. No guest instruction runs, the host clock stands
  still; the core counts the time on. Testable without QEMU.
- 2026-12-19: inputs during that time are dropped: the chip is in reset.
- 2026-12-19: test only on the ESP32-S3: no `panic` image for the ESP32, the
  build script is in the area of 018 (locked). Same code for both chips.

## Test changes

None.

## Open problems

None.
