# Bluetooth LE (ESP32, ESP32-S3)

Bluetooth Low Energy of `esp32` and `esp32s3` on the simulated radio medium
([radio.md](radio.md)), emu#027. The firmware keeps its host stack, NimBLE of
ESP-IDF, unchanged. Controller (HCI) and link layer run in the bridge
(`bridge/src/ble/`). Simulated phones run a script.

## Use

```sh
lohuwika-emu serve --target esp32s3 --firmware ble_sensor.bin \
    --radio examples/esp32s3-ble-sensor/cosim.toml [--radio-node board]
```

`--radio` and `--radio-node`: as for Wi-Fi ([wifi.md](wifi.md)). Without
`--radio` NimBLE starts but never calls `sync_cb`; log line of the component:
`no lohuwika-wifi device; serve with --radio <cosim.toml>`.

Firmware: add the component `examples/components/lohuwika_ble/`
(`EXTRA_COMPONENT_DIRS`, and to `PRIV_REQUIRES` of `main`) and these settings,
see [examples/esp32s3-ble-sensor/](../examples/esp32s3-ble-sensor/CMakeLists.txt):

```
CONFIG_BT_ENABLED=y
CONFIG_BT_NIMBLE_ENABLED=y
CONFIG_BT_CONTROLLER_DISABLED=y
CONFIG_BT_NIMBLE_TRANSPORT_UART=n
```

The firmware code stays the same as on hardware. Only these settings and the
component differ: no controller blob, no PHY calibration. `esp_bt_controller_*`
does not exist in this build; `nimble_port_init` does not need it.

## Phone: `[[radio.ble_central]]`

```toml
[[radio.ble_central]]
id = "phone"            # radio node id, default phone<k> (k from 1)
position = [3, 0, 1]    # m, required
script = "phone.jsonl"  # required, relative to this file
log = "phone.log"       # relative to this file; missing: stderr
tx_power_dbm = 8        # -10..30, default 8
antenna_gain_dbi = 0
sensitivity_dbm = -90   # default: [radio] value
```

The default of `tx_power_dbm` for a `[[radio.node]]` is 20 dBm (Wi-Fi). Set it
for the board, for example 9 dBm, if RSSI at the phone matters.

### Script

JSON lines, one step per line, from t = 0. Empty lines and lines that start
with `#` are skipped. The next step starts when the one before is done.

| Step | Fields | Done when |
|---|---|---|
| `{"op":"scan"}` | `timeout_s` (default 1) | the time is over; logs every name heard |
| `{"op":"connect","name":"sensor"}` | `timeout_s` (default 10) | connected, characteristics known |
| `{"op":"read","char":"2a19"}` | | value read |
| `{"op":"write","char":"fff2","value":"2a"}` | `value` hex, 1 to 244 bytes; `response` (default true) | answered, or sent if `response` is false |
| `{"op":"subscribe","char":"fff1"}` | | notifications on (indications if there are no notifications) |
| `{"op":"wait_notify","count":10}` | `count` (default 1), `timeout_s` (default 10) | `count` notifications since the last `wait_notify` or the connection |
| `{"op":"wait","ms":100}` | | the time is over |
| `{"op":"move","position":[50,0,1]}` | m | at once |
| `{"op":"wait_disconnect"}` | `timeout_s` (default 10) | link lost or closed |
| `{"op":"disconnect"}` | | link closed |

`char`: UUID with 4 or 32 hex digits (`-` allowed). `name`: complete or
shortened name in advertising data or scan response.

### Log

One JSON line per event: `t` (ps), `node`, `event` and its fields.

```
{"t":50939252000,"node":"phone","event":"found","name":"sensor","address":"00:00:00:00:00:02","rssi":-41}
```

| `event` | Fields |
|---|---|
| `found` | `name`, `address`, `rssi` (dBm) |
| `connected`, `done` | |
| `read` | `char`, `value` (hex), `rssi` |
| `written` | `char`, `value` |
| `subscribed` | `char` |
| `notify`, `indicate` | `char`, `value`, `rssi` |
| `moved` | `position` |
| `disconnected` | `reason` (HCI error code, decimal) |
| `error` | `code`, `text`; the script ends |

A script error ends the script and gives a warning on stderr. The emulator runs
on, its exit code does not change.

## Model

- **Frames** on LE 1M with their airtime: `ADV_IND`, `ADV_DIRECT_IND`,
  `ADV_NONCONN_IND`, `ADV_SCAN_IND`, `SCAN_REQ`, `SCAN_RSP`, `CONNECT_IND` on
  channels 37, 38, 39; data and control on 0 to 36 (channel selection
  algorithm #1). 150 us between frames of one exchange.
- **Advertising:** interval plus 0 to 10 ms random delay per event, from the
  seed.
- **Connection:** acknowledge and retransmission, more data, fragments of up to
  251 bytes (data length extension), parameter update, feature and version
  exchange, termination. The peripheral listens at every event, also with
  latency.
- **Loss:** distance, walls, interference and collisions as in
  [radio.md](radio.md). Lost frames are sent again at the next event. Supervision
  timeout: reason `0x08`. Not established within 6 events: `0x3e`.
- **One radio per chip:** connection events go before advertising, scanning
  fills the rest. A frame that falls into a frame of the Wi-Fi side is lost.
- **Phone:** scans 60 ms per channel without gaps, interval 30 ms, supervision
  timeout 4 s, ATT_MTU 247. Grants parameter requests, refuses pairing.
- **Time:** deterministic, like Wi-Fi. `EN` low: radio off at once, peers lose
  the link by timeout.
- **Power:** `radio` states `off`, `rx`, `tx` ([power.md](power.md)). Between
  advertising or connection events the radio is `off`.

Controller: Bluetooth 4.2, features ping, data length extension,
peripheral-initiated feature exchange. Up to 9 connections, 12 entries in the
filter accept list, 12 ACL buffers of 251 bytes. Public address: `ESP_MAC_BT`.

A command that does not exist here gets `Command Status` with "Unknown HCI
Command" (`0x01`) and, once per command, the warning `EMU083`. NimBLE on the
ESP32 asks for flow control (`0x0c31`) at start and runs without it.
Commands for the resolving list and privacy mode are accepted without effect.

## Firmware link

Second mailbox of the device `lohuwika-wifi`: ESP32 `0x3ff73100`, ESP32-S3
`0x60033100`, interrupt source `ETS_BT_MAC_INTR_SOURCE`. Registers:
[qemu/hooks/lohuwika_wifi.h](../qemu/hooks/lohuwika_wifi.h). Message: byte `0xb0`
and an H4 packet, or `0xb0`, `0x00` and the device address (little endian),
which starts the controller.

## Errors and warnings

| Code | Text |
|---|---|
| `EMU064` | `radio config line <n>: <reason>` (also `[[radio.ble_central]]` keys) |
| `EMU080` | warning `ble device '<name>' not found within <n> s` |
| `EMU081` | `cannot read ble script '<path>': <reason>`; `ble script '<path>' line <n>: <reason>` |
| `EMU082` | warning `ble <step> failed: <reason>` |
| `EMU083` | warning `ble HCI command 0x<opcode> of '<id>' not supported, answered with 'unknown command'` |
| `EMU084` | `cannot write ble log '<path>': <reason>`; as a warning during the run |

`EMU085` to `EMU089`: reserved.

## Limits

- NimBLE only. Bluedroid needs its own HCI driver component.
- No encryption, pairing, private addresses (own address type 2 or 3),
  extended or periodic advertising, LE 2M, Coded PHY, isochronous channels,
  Bluetooth Classic.
- Two boards: the second one as `[[radio.board]]` ([wifi.md](wifi.md), emu#026).
  Tested in the library (`bridge/tests/ble.rs`), not with two firmwares.
- Wi-Fi and Bluetooth LE together on one chip: tested in the library, not with
  a firmware.
- Tests: [bridge/tests/ble.rs](../bridge/tests/ble.rs),
  [cli/tests/esp32/ble.rs](../cli/tests/esp32/ble.rs).
