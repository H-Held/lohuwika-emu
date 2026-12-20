# 026 - Progress

Updated: 2026-12-20 00:40 UTC

## State

Code, examples, docs done. Checks C1 to C7 green (`cli/tests/esp32/espnow.rs`). Lock ID: 20261220T000328Z-870e4060.

## Next step

Full test run, `SUMMARY.md`, merge. Images `wifi_http`, `adc_wifi`, `espnow_*` must be
built with the new shim (`sh scripts/build-examples-esp32.sh`).

## Decisions and assumptions

- 2026-12-20: further boards are `[[radio.board]]` tables (firmware, position,
  log): own QEMU processes inside the same `serve`, one `World`. Reason: the
  protocol has one chip per endpoint; a medium shared by several `serve`
  processes would block (the engine advances one endpoint after the other).
- 2026-12-20: all emulators run in steps of at most 500 us. ESP-NOW frames take
  at least 536 us at 1 Mbit/s, so none is late. Shorter Wi-Fi frames between
  boards can reach the firmware up to 500 us late. Deterministic.
- 2026-12-20: base MAC from an eFuse file per QEMU, no QEMU patch. Key `mac`.
- 2026-12-20: version 1 of ESP-NOW: 250 bytes (R1), `esp_now_get_version` 1.
  ESP-IDF v6.1.1 knows version 2 with 1470 bytes: ticket says 250.
- 2026-12-20: idle station has a channel (1, `esp_wifi_set_channel`), as on the
  chip; before, it heard every channel.

## Rejected approaches

- Several `serve` processes on one medium: see above.
- ESP-NOW in the library only: no firmware could be tested.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test -p lohuwika-emu-bridge --release --locked --test espnow` | 9 passed |
| `esp32` tests `espnow::`, `wifi`, `adc` | 30 passed, 1 ignored |

## Test changes

None.

## Open problems

None.
