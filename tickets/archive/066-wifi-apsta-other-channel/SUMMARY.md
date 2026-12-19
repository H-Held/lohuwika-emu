# 066 - Summary

- Result: the station joins a network on any channel while the own access point
  runs. The own access point moves to that channel and announces the change to
  its clients; emulated stations follow without a disconnect. A direct change
  between networks on two channels works too (same cause, station mode only).
- Merged into: dev
- Version impact: Z
- Last complete progress: commit `37161b8`, `tickets/066-wifi-apsta-other-channel/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-19 | Access point moves when the authentication starts | ESP-IDF v6.1.1 `overview.rst`, "Home Channel": the station's channel has priority |
| 2026-12-19 | It stays on the new channel after a failed join or the end of the link | ESP-IDF documents no way back in the 2.4 GHz band; not checked on a real chip |
| 2026-12-19 | Connected clients get a channel switch announcement in 3 beacons, the join waits about 0.3 s | ESP-IDF announces it; 3 is its default `csa_count` |
| 2026-12-19 | Frames for another channel no longer block the queue (`attempt`) | R3; also the cause of the failed change between networks |
| 2026-12-19 | A following station moves its own access point without announcement | rare chain of two access points; kept simple |

## Rejected approaches

- Clients simply lose the link (reason 200 after 6 s): a real ESP32 keeps them.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge --test wifi` on base code | 19 passed, 6 failed (bug shown) |
| same, with fix (C1 to C5, clients follow, change of network) | 25 passed, 0 failed |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 382 passed, 0 failed, 3 ignored |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- wifi::speed_medium` (QEMU) | 4 passed, 0 failed |
| `cargo fmt --check`, `cargo clippy ... -D warnings`, `cargo deny check` | ok |

## Test changes

None.

## Not verified, open points

- No firmware test in QEMU for station plus access point: checked in the radio
  model only. The shim does not send `WIFI_EVENT_HOME_CHANNEL_CHANGE`.
- Windows not run.
