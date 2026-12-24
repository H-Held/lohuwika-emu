# 026 - Summary

Merged: 2026-12-20 into `dev`. Version impact: Y.

## Result

- R1: `esp_now_*` API of ESP-IDF in the `esp_wifi` shim
  (`examples/components/esp_wifi/esp_now.c`), version 1, 250 bytes; unicast,
  broadcast, keys as a flag; `esp_wifi_set_channel`, `esp_wifi_get_channel`.
- R2: send status from the medium: success only with the ACK, 7 attempts.
- R3: `[[radio.board]]`: further boards with their own firmware in one `serve`;
  `examples/espnow-pair/` (`sender`, `receiver`, `keys`).
- `EMU073`, `EMU074`. Docs: `docs/wifi.md`.
- Images with the shim must be built again: `sh scripts/build-examples-esp32.sh`.
  QEMU: no change.

## Decisions

- 2026-12-20: further boards run in the same `serve`, one `World`. Reason: the
  protocol has one chip per endpoint, and the engine advances endpoints one
  after the other, so `serve` processes sharing a medium would block.
- 2026-12-20: common steps of at most 500 us. ESP-NOW frames take at least
  536 us, none is late. Short Wi-Fi frames between boards: up to 500 us late.
- 2026-12-20: MAC address of a board from an eFuse file, no QEMU patch.
- 2026-12-20: version 1 although ESP-IDF v6.1.1 has version 2 (1470 bytes).
  Reason: the ticket asks for 250 bytes and the argument error above.
- 2026-12-20: key mismatch: the receiver drops the frame, the sender still sees
  success. Reason: the radio acknowledges. Assumed, not measured on a chip.
- 2026-12-20: an idle station listens on one channel (1), not on all, as a radio
  can only be on one.

## Rejected approaches

- ESP-NOW in the library only: no firmware could be tested.

## Tests

Linux. fmt, clippy, deny: ok.

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` on 566d9f5 | 643 passed, 0 failed, 7 ignored |

- C1, C2, C3, C5: `esp32s3_receiver_gets_the_counters_in_order`, `esp32_...`.
- C4, C7: `a_receiver_out_of_range_gets_nothing_and_the_sender_knows`.
- C6: `broadcast_reaches_the_boards_in_range`.
- Keys, channel, peer list: `only_frames_with_the_right_key_arrive`.
- Medium: `bridge/tests/espnow.rs` (9 tests).

## Test changes

None.

## Open points

- The endpoint has the MAC address `00:00:00:00:00:00`, no key to change it.
- Wi-Fi or Bluetooth LE between two firmwares: possible, not tested.
- Not run here: Windows, macOS.
- Last complete `PROGRESS.md`: 566d9f5.
