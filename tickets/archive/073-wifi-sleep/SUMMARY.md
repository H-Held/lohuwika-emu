# 073 - Summary

Merged: 2026-12-25 into `dev`. Version impact: Z.

## Result

Light and deep sleep of the `esp32s3` turn the simulated radio off, also
without an agreed `power` (R3). Deep sleep is `World::power_off` (as `EN`
low, 072): `off` at the start, no frame, no deauthentication; after the
boot the firmware joins again (R1). Light sleep (`World::light_sleep`,
`World::wake`): the radio (Wi-Fi and Bluetooth LE) sends and takes nothing
until the wake-up (R2). QEMU reports every sleep change as a line
`sleep <t> <state>` (new core function `lohuwika_emu_sleep`, hook ABI 1;
hooks `lohuwika_emu_core.c`, `lohuwika_emu_cpu.c`; no patch changed).
Example `examples/esp32s3-wifi-sleep` (`wifi_sleep.bin`). QEMU must be built
again (`sh scripts/build-qemu.sh`).

## Decisions

- 2026-12-25: own `sleep` line, always sent, instead of `power 1` always on:
  `power` stops the run at every WAITI.
- 2026-12-25: what the firmware sees after a light sleep: the link stays if
  the sleep is short; a sleep over the beacon timeout (6 s) ends it with
  reason 200, delivered after the wake-up. Source: ESP-IDF v6.1.1
  `docs/en/api-reference/system/sleep_modes.rst`: "Wi-Fi and Bluetooth
  connections are not maintained in Deep-sleep or Light-sleep mode, even if
  these functions are not called."
- 2026-12-25: frames queued before a light sleep go out after it; frames
  made during it (beacons, retries) are dropped; world timers go on.
- 2026-12-25: the sleeping node stays tuned (the medium has no "deaf"
  tuning); it takes no frame, sends no ACK.
- 2026-12-25: Bluetooth LE also stops in a light sleep (same source).
- 2026-12-25: same time order in the adapter: wake-up, then firmware
  messages, then a sleep start.

## Rejected approaches

- `power 1` always with Wi-Fi and CPU states dropped in the bridge: a stop
  at every WAITI.
- Untuning the node in the medium: `None` means every channel.

## Tests

| Check | Test |
|---|---|
| C1, C2, C3, C4 | `sleep_turns_the_radio_off_and_the_firmware_joins_again` (`cli/tests/esp32/wifi.rs`, firmware, `power`) |
| C5, R3 | `sleep_turns_the_radio_off_also_without_power` (firmware, no `power`) |
| C2, C4 | `light_sleep_silences_a_connected_station_until_the_wake_up`, `light_sleep_over_the_beacon_timeout_ends_the_link_without_goodbye`, `light_sleep_of_the_own_access_point_stops_its_beacons` (`bridge/tests/wifi.rs`) |
| negative | `wake_without_sleep_and_sleep_before_the_start_change_nothing`, `bad_sleep_line_is_an_error`, `sleep_lines_are_kept_apart_from_the_stops`, `sleep_changes_without_and_with_power_on` (ABI) |

Before the fix: both firmware tests fail with the QEMU of dev (no `sleep`
line): "timeout" after "light 7000", no "wifi: disconnected 200".

| Command | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | ok |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |
| `cargo test --workspace --release --locked --no-fail-fast` on a27695a | 744 passed, 0 failed, 12 ignored |

Not run here: Windows, macOS.

## Test changes

None.

## Open points

- Wi-Fi as a wake-up source and modem sleep: out of scope.
- `esp32` has no sleep model (power.md); nothing to do there yet.

## Last complete PROGRESS.md

Commit f8f68e8.
