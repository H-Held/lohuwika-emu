# 101 - Progress

Updated: 2026-12-31 01:11 UTC

## State

Done: script, tests, changelog. The bug is real (C2): CI run 52875736112, Windows, old probe: `powershell` stopped with `NativeCommandError` in
the probe, `pwsh` built the package.

## Next step

CI on Linux, macOS and Windows, then merge together with emu#102.

## Decisions and assumptions

- 2026-12-31: the test compares the manifest (SHA-256 of every file), not the bytes of the archive: `py -3` was another Python on the CI
  machine and packed other bytes.

## Test changes

None.
