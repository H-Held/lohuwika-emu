# 027 - Summary

Merged: 2026-12-20 into `dev`. Version impact: Y.

## Result

- R1: simulated Bluetooth LE controller in the bridge (`bridge/src/ble/`): HCI
  and link layer on the radio medium (advertising, scan, connection,
  retransmission, GATT data). Firmware: NimBLE of ESP-IDF, unchanged.
- R2: simulated phone `[[radio.ble_central]]` with script and log (JSON lines).
- R3: RSSI, loss and supervision timeout from distance, walls, interference.
- R4: `examples/esp32s3-ble-sensor/`, built for both chips.
- `EMU080` to `EMU084`. Docs: `docs/ble.md`.
- QEMU must be built again: `sh scripts/build-qemu.sh`.

## Decisions

- 2026-12-20: HCI shim. NimBLE runs host only (`BT_CONTROLLER_DISABLED`), the
  component `examples/components/lohuwika_ble/` carries HCI packets. Reason: no
  blob, no patched ESP-IDF.
- 2026-12-20: second mailbox of `lohuwika-wifi` in the existing hook files. Reason:
  Wi-Fi and BLE in one firmware; `scripts/build-qemu.sh` belongs to locked 018.
- 2026-12-20: controller is Bluetooth 4.2, LE 1M. Other commands: "unknown
  command" and `EMU083` once per command.
- 2026-12-20: script errors (`EMU080`, `EMU082`) are warnings. The script ends,
  the emulator runs on, exit code unchanged. Reason: the ticket says the script
  ends.
- 2026-12-20: resolving list and privacy mode commands accepted without effect.
  Reason: NimBLE sends them at start; own private addresses are refused.

## Rejected approaches

- Replacing `esp_bt_controller_*` under an enabled controller: needs a patched
  ESP-IDF `bt` component.

## Tests

Linux. fmt, clippy, deny: ok.

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` on ed359cf | 626 passed, 0 failed, 7 ignored |

- C1, C3, C5, C7: `esp32s3_sensor_sends_ten_notifications_to_the_phone`,
  `esp32_sensor_sends_ten_notifications_to_the_phone`.
- C2, C8: `a_device_that_does_not_advertise_is_emu080`.
- C4: `a_phone_out_of_range_is_a_supervision_timeout`.
- C6: `a_wall_of_10_db_lowers_the_rssi_by_10_db`.
- Link layer, two boards, Wi-Fi plus BLE, interference: `bridge/tests/ble.rs`.

## Test changes

None.

## Open points

- Help text of `serve --radio` names only Wi-Fi.
- Bluedroid, pairing, encryption: not done, see limits in `docs/ble.md`.
- Wi-Fi plus BLE: library test only, no firmware.
- Not run here: Windows, macOS.
- Last complete `PROGRESS.md`: ed359cf.
