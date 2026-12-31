# 102 - Progress

Updated: 2026-12-31 01:11 UTC

## State

Done: script, test, changelog. The test failed with the old script on Linux, macOS and Windows (CI run 52871172677, C3).

## Next step

CI on Linux, macOS and Windows, then merge together with emu#101.

## Decisions and assumptions

- 2026-12-31: `PROCESSOR_ARCHITECTURE` of the machine, not `OSArchitecture` alone: old .NET versions report x64 to an x64 program on ARM64.
- 2026-12-31: `LOHUWIKA_EMU_PACKAGE_ARCH` is a hook for the tests, as `LOHUWIKA_EMU_PACKAGE_ANY_OS`. On Windows the tests also run without it.

## Test changes

None.
