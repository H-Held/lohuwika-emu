# 027 - Progress

## State

2026-12-20: design, no code yet.

## Next step

1. Controller and link layer in `bridge/src/ble/` with library tests.
2. Mailbox, shim `examples/components/lohuwika_ble/`, example.
3. Phone (`[[radio.ble_central]]`, script), CLI tests C1 to C8, docs.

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

None yet.

## Open problems

- Bluedroid host: not covered by the NimBLE transport. Decide after NimBLE runs.
