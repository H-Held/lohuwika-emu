# 027 - Progress

## State

2026-12-20: code done, checks C1 to C8 green on both chips (`cli/tests/esp32/ble.rs`,
`bridge/tests/ble.rs`). QEMU must be rebuilt (second mailbox).

## Next step

1. Docs (`docs/ble.md`), CHANGELOG, `scripts/build-examples-esp32.sh`.
2. Full test run, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-20: firmware side is NimBLE of ESP-IDF, unchanged, in host-only mode
  (`BT_CONTROLLER_DISABLED`, `BT_NIMBLE_TRANSPORT_UART=n`). A small component
  gives `ble_transport_to_ll_cmd_impl`, `_acl_impl`, `ble_transport_ll_init`
  and moves HCI packets through a mailbox. No blob, no patched ESP-IDF.
- 2026-12-20: controller (HCI) and link layer run in the bridge, like the Wi-Fi
  MAC of 025.
- 2026-12-20: mailbox = second instance of the Wi-Fi mailbox registers, in
  `qemu/hooks/lohuwika_wifi.c`: no new hook file, because `scripts/build-qemu.sh`
  belongs to locked ticket 018.

## Rejected approaches

- Replacing `esp_bt_controller_*` and VHCI under an enabled controller: needs
  the ESP-IDF `bt` component without its blob, so a patched ESP-IDF.

## Tests

- `cargo test -p lohuwika-emu-bridge --release --locked --test ble`: 9 passed.
- `cargo test -p lohuwika-emu --release --locked --test esp32 ble::`: 6 passed.

## Open problems

- Bluedroid host: needs its own HCI driver component. Not done, the goal says
  NimBLE or Bluedroid. Documented as a limit.
