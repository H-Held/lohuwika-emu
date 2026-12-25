# 086 - Progress

Updated: 2026-12-25 06:05 UTC

## State

Started. Reading the QEMU GPIO, IO_MUX and RTC IO models of both chips.

## Next step

New QEMU patch (number 0024; 0023 is taken by emu#091): pull bits of the
ESP32-S3 IO_MUX and of the ESP32 RTC IO pads reach the input level of an
undriven pad.

## Decisions and assumptions

- 2026-12-25: patch number 0024, because emu#091 uses 0023 on its branch.

## Ideas

## Rejected approaches

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
