# 066 - Progress

Updated: 2026-12-19 UTC

## State

Fix (`bridge/src/wifi/world.rs`, `frame.rs`) and tests (`bridge/tests/wifi.rs`)
done, `docs/wifi.md` updated.

## Next step

All fast tests, `speed_medium` Wi-Fi tests, SUMMARY, merge.

## Decisions and assumptions

- 2026-12-19: the own access point moves when the authentication starts, and
  stays on the new channel after a failed join or the end of the link. ESP-IDF
  documents the move ("Home Channel"), not a way back in the 2.4 GHz band.
- 2026-12-19: clients get a channel switch announcement (element 37) in 3
  beacons, ESP-IDF's default `csa_count`; emulated stations follow.
- 2026-12-19: an emulated station that follows and has an own access point moves
  that one without announcement.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --test wifi`, base code | 19 passed, 6 failed (reason 2) |
| same, with fix | 25 passed, 0 failed |

## Test changes

None.

## Open problems

None.
