# 072 - Summary

Merged: 2026-12-19 into `dev`. Version impact: Z.

## Result

`EN` low turns the simulated Wi-Fi of the node off at the time of the edge:
`World::power_off`, called by the QEMU adapter. Nothing queued goes out, no
deauthentication, peers lose the link by timeout. After `EN` high the firmware
joins again.

## Decisions

- 2026-12-19: a frame on the air at the edge still arrives: the medium has no
  cut frames. The state is `off` at the edge all the same.
- 2026-12-19: the sequence number of the radio goes on after a restart, so the
  duplicate filter of a peer drops nothing.

## Tests

| Check | Test |
|---|---|
| C1, C2 | `en_low_turns_the_radio_off_and_en_high_joins_again` (firmware), `power_off_silences_a_connected_station_without_goodbye` |
| C3 | `power_off_silences_a_connected_station_without_goodbye`: no frame at all after the edge |
| C4 | both tests above |
| R2 | `power_off_of_an_access_point_is_a_beacon_timeout_for_its_station` |
| edge case | `power_off_before_the_start_changes_nothing` |

Before the fix: no `radio` message within 500 ms after `EN` low (throwaway
firmware test on 071). With a `power_off` that keeps timers and queue, two of
the three simulation tests fail.

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on 6a97ab0 | 584 passed, 0 failed, 8 ignored |

Not run here: Windows, macOS.

## Test changes

None. `serve_with` in `cli/tests/esp32/wifi.rs` also maps `EN` as `in`, asserts
unchanged.

## Open points

None.

## Last complete PROGRESS.md

Commit 6a97ab0.
