# Wi-Fi (ESP32, ESP32-S3)

Station and soft-AP of `esp32` and `esp32s3` on the simulated radio medium
([radio.md](radio.md)), emu#025. The firmware keeps the ESP-IDF `esp_wifi`
API; the 802.11 MAC, the access points and their IPv4 side run in the
bridge (`bridge/src/wifi/`).

## Use

```sh
lohuwika-emu serve --target esp32s3 --firmware wifi_http.bin \
    --radio examples/esp32s3-wifi-http/cosim.toml [--radio-node board]
```

- `--radio <file>`: co-simulation file with `[radio]`, `[[radio.node]]`,
  `[[radio.wall]]`, `[[radio.interferer]]`, `[[radio.ap]]` and
  `[[radio.board]]`.
- `--radio-node <id>`: the `[[radio.node]]` of this endpoint. Default: the
  only one; with more nodes it is required. Other nodes stay silent. Boards
  with a firmware of their own: [`[[radio.board]]`](#further-boards-radioboard).
- Without `--radio` the firmware has no Wi-Fi device: `esp_wifi_init`
  returns `ESP_ERR_NOT_FOUND`.

Firmware: build the ESP-IDF project with the shim component
`examples/components/esp_wifi/` (`EXTRA_COMPONENT_DIRS`, see
[examples/esp32s3-wifi-http/CMakeLists.txt](../examples/esp32s3-wifi-http/CMakeLists.txt)).
It replaces ESP-IDF's `esp_wifi` (same name) and uses ESP-IDF's netif glue
(`wifi_default.c`, `wifi_netif.c`) unchanged: `esp_netif`, lwIP, DHCP
client, `IP_EVENT_STA_GOT_IP`, sockets and `esp_http_client` work as on
hardware. No Wi-Fi blob, no PHY calibration.

## Access point: `[[radio.ap]]`

```toml
[[radio.ap]]
id = "ap1"              # radio node id, default ap<k> (k from 1)
ssid = "lohuwika-lab"     # 1 to 32 bytes, required
psk = "emulated-psk"    # 8 to 63 printable ASCII; missing or "": open
channel = 6             # Wi-Fi 1..13, required
position = [0, 0, 2]    # m, required
tx_power_dbm = 20       # -10..30, default 20
antenna_gain_dbi = 0
sensitivity_dbm = -85   # default: [radio] value
bridge = "nat"          # none (default), nat or tap
address = "192.168.4.1" # its /24 network; DHCP gives .100 to .199
```

Every access point is also a radio node (walls, interferers and distance
apply to it). The access point answers ARP and ping, runs DHCP (lease
7200 s, /24, gateway = its address, no DNS server) and with `bridge = "nat"` forwards
TCP and UDP to host sockets: the access point's own address is the host's
`127.0.0.1`, other addresses are themselves. `bridge = "tap"` is not
supported: warning `EMU070 wifi host bridge unavailable: TAP is not
supported, use bridge = "nat"` on stderr, the radio part still runs.

## Further boards: `[[radio.board]]`

```toml
[[radio.board]]
id = "receiver"         # radio node id, default board<k> (k from 1)
position = [10, 0, 1]   # m, required
firmware = "recv.bin"   # flash image, required, relative to this file
target = "esp32s3"      # esp32 or esp32s3; default: as the endpoint
log = "receiver.log"    # output of UART0, relative to this file; missing: stderr
mac = "02:4d:53:01:00:04" # base MAC address, unicast; default 02:4d:53:01:00:<4 k>
tx_power_dbm = 20       # -10..30, default 20
antenna_gain_dbi = 0
sensitivity_dbm = -90   # default: [radio] value
```

emu#026. Every such board runs its firmware in its own emulator inside the same
`serve`: ESP-NOW, station and access point, Bluetooth LE between real
firmwares. Only the radio and UART0 of these boards work: no pins in the
circuit, no ADC, no `--module`. Station address = base address, access point
base + 1, Bluetooth base + 2. The endpoint itself has the base address
`00:00:00:00:00:00`.

- **Time:** all boards run in common steps of at most 500 us (shorter at radio
  events). A message for a firmware can be up to one step late if its frame is
  shorter than that (fast Wi-Fi data between boards); ESP-NOW is never late.
  Deterministic.
- **Speed:** every board costs as much as the endpoint, the steps cost extra.
- **stderr** without `log`: one line `<id>: <text>` per line.
- A board that ends (panic, `esp_restart`) ends the run: `EMU073`.

## ESP-NOW

emu#026. `esp_now_*` of ESP-IDF in the same shim, version 1 (payload 1 to 250
bytes). Example: [examples/espnow-pair/](../examples/espnow-pair/cosim.toml).

- Unicast: acknowledged, up to 7 attempts. The send callback says
  `ESP_NOW_SEND_SUCCESS` only if the ACK came. Broadcast: no ACK, always success.
- 1 Mbit/s, vendor action frames. Both sides need the same channel:
  `esp_wifi_set_channel`, the access point's, or that of the network the station
  is in. After `esp_wifi_start`: 1.
- An ACK comes from the radio, as on the chip: also if the receiver did not call
  `esp_now_init`, or dropped the frame because of its key.
- Keys: not encrypted on the air. The frame carries a hash of PMK and LMK; the
  receiver drops it if its peer entry has another key or none, and plain unicast
  frames of a peer with a key. Encrypted multicast peer: `ESP_ERR_ESPNOW_ARG`.
- Errors as in ESP-IDF: `ESP_ERR_ESPNOW_NOT_INIT`, `_ARG` (payload 0 or over 250
  bytes), `_NOT_FOUND`, `_EXIST`, `_FULL` (20 peers, 6 with a key), `_IF`, `_CHAN`,
  `_NO_MEM` (32 frames on the way).
- Without effect: `esp_now_set_wake_window`, `esp_now_set_peer_rate_config`.
  Missing (link error): `esp_now_switch_channel_tx`, `esp_now_remain_on_channel`,
  `esp_now_set_user_oui`, `esp_now_get_user_oui`.

## Supported esp_wifi API

`esp_wifi_init`, `deinit`, `set_mode`, `get_mode`, `start`, `stop`,
`restore`, `connect`, `disconnect`, `set_config`, `get_config`,
`scan_start` (blocking or not), `scan_stop`, `scan_get_ap_num`,
`scan_get_ap_records`, `scan_get_ap_record`, `clear_ap_list`,
`sta_get_ap_info`, `sta_get_rssi`, `deauth_sta`, `ap_get_sta_list`,
`get_mac`, `set_mac`, `set_channel` (1 to 13; `ESP_FAIL` while the station has
or joins a network), `get_channel`. Accepted without effect: `set_ps`, `get_ps`,
`set_storage`, `set_bandwidth`, `set_protocol`, `set_country_code`,
`set_max_tx_power`. Others: link error.

Events: `WIFI_EVENT_STA_START`, `STA_STOP`, `STA_CONNECTED`,
`STA_DISCONNECTED` (reason, RSSI), `SCAN_DONE`, `AP_START`, `AP_STOP`,
`AP_STACONNECTED`, `AP_STADISCONNECTED`; `IP_EVENT_STA_GOT_IP` from
ESP-IDF's DHCP client.

Disconnect reasons (`wifi_err_reason_t`):

| Reason | When |
|---|---|
| 15 `4WAY_HANDSHAKE_TIMEOUT` | wrong passphrase: the access point sends message 1 four times, 1 s apart, then deauthenticates (3 to 6 s after `connect`) |
| 201 `NO_AP_FOUND` | no access point with the SSID heard on the channel(s) (out of range, behind walls) |
| 210 `NO_AP_FOUND_W_COMPATIBLE_SECURITY` | WPA2 network, but no password set |
| 200 `BEACON_TIMEOUT` | no beacon for 6 s while connected (moved out of range) |
| 2 `AUTH_EXPIRE`, 203 `ASSOC_FAIL` | no answer to authentication or association, 3 tries 200 ms apart |
| 204 `HANDSHAKE_TIMEOUT` | handshake not finished within 10 s |
| 5 `ASSOC_TOOMANY` | the access point is full (`max_connection`) |
| 8 `ASSOC_LEAVE` | `esp_wifi_disconnect` |
| 3 `AUTH_LEAVE` | the soft-AP or a simulated access point stops |

## Model

- Frames: beacons every 102.4 ms (1 Mbit/s), probe request and response,
  authentication (open system), association, WPA2 4-way handshake
  (EAPOL-Key frames, MIC from the passphrase), data with LLC/SNAP. ACK
  after SIFS, up to 7 attempts, contention window 15 to 1023 slots,
  carrier sense at -82 dBm, duplicate filter by sequence number.
- Rate by link margin over sensitivity: 54, 36, 24, 12, 6 Mbit/s at 30,
  25, 20, 15, 10 dB, else 1 Mbit/s. Distance, walls and interference so
  change RSSI, retries and throughput.
- Scan: every channel 1 to 13 (or the one given) for the dwell time
  (`scan_time.active.max`, default 120 ms); results sorted by RSSI.
- Station plus own access point (`WIFI_MODE_APSTA`): one radio, so the own
  access point moves to the channel of the network the station joins, as in
  ESP-IDF ("Home Channel"). With connected clients it first announces the
  change in 3 beacons (about 0.3 s, the join waits), emulated stations follow
  without a disconnect. It stays on that channel when the join fails or the
  link ends; `esp_wifi_start` sets the configured channel again.
- No real cryptography: the handshake shows right or wrong passphrase,
  data frames are not encrypted.
- Time: the bridge stops QEMU at every time the radio needs (frame ends,
  timeouts) and gives frames to the firmware at their time. Runs are
  deterministic: same files, same seed, same `advance` calls, same output.

- `EN` low (emu#072): the radio is off at once, nothing queued goes out, no
  deauthentication. Peers lose the link by timeout. A frame on the air at that
  time still arrives. After `EN` high the firmware starts and joins again.
- Light and deep sleep (`esp32s3`, emu#073), also without `power`: deep
  sleep is as `EN` low. In a light sleep the radio (Wi-Fi and Bluetooth LE)
  sends and takes nothing until the wake-up: no ACK, no beacon of an own
  access point, frames made meanwhile are dropped, frames queued before go
  out after it. Timers go on, so a sleep over 6 s ends the link with reason
  200 `BEACON_TIMEOUT`; the firmware gets the event after the wake-up. As
  on the chip: ESP-IDF, `sleep_modes.rst`: "Wi-Fi and Bluetooth connections
  are not maintained in Deep-sleep or Light-sleep mode". Example:
  [examples/esp32s3-wifi-sleep/](../examples/esp32s3-wifi-sleep/main/main.c).
- Radio states `off`, `rx`, `tx` as `power` messages: [power.md](power.md).

## Firmware link (lohuwika-wifi device)

Mailbox device at the Wi-Fi MAC address of the chip (ESP32 `0x3ff73000`,
ESP32-S3 `0x60033000`), interrupt source 0 (`ETS_WIFI_MAC_INTR_SOURCE`),
added by `-object lohuwika-emu,id=lohuwika,wifi=on` (QEMU patch 0013).
Registers: [qemu/hooks/lohuwika_wifi.h](../qemu/hooks/lohuwika_wifi.h).
Messages (binary, little endian): [bridge/src/wifi/msg.rs](../bridge/src/wifi/msg.rs);
on the QEMU line protocol `wifi <ps> <hex>` both ways.

## Errors and warnings

| Code | Text |
|---|---|
| `EMU064` | `radio config line <n>: <reason>` (also `[[radio.ap]]` keys) |
| `EMU065` | `unknown radio node '<id>'` (`--radio-node`) |
| `EMU069` | `cannot read '<path>': <reason>` (`--radio`) |
| `EMU070` | warning `wifi host bridge unavailable: <reason>` |
| `EMU071` | warning `wifi message from '<id>' not understood: <hex>` |
| `EMU072` | `'--radio-node' needs '--radio <file>'`; `'<path>' has <n> radio nodes; choose one with '--radio-node <id>'` |

| `EMU073` | `radio board '<id>': <code> <text>` (its emulator did not start or ended) |
| `EMU074` | `cannot write log '<path>' of radio board '<id>': <reason>`; as a warning during the run |

`EMU075` to `EMU079`: reserved.

## Limits

- One endpoint per `serve`: only one board has its pins in the circuit, others on
  the medium are `[[radio.board]]`. Two `serve` do not share a medium.
- Bluetooth LE: [ble.md](ble.md).
- No WPA3, WEP, enterprise, 802.11n aggregation, power save, roaming,
  promiscuous mode, ESP-NOW version 2 (1470 bytes).
- NAT: no ICMP to the host, no inbound connections; TCP window 8 segments.
  A TCP connection ends when the firmware acknowledges nothing for 30 s
  (150 repeats, 200 ms apart).
- Tests: [bridge/tests/wifi.rs](../bridge/tests/wifi.rs),
  [bridge/tests/espnow.rs](../bridge/tests/espnow.rs),
  [cli/tests/esp32/wifi.rs](../cli/tests/esp32/wifi.rs),
  [cli/tests/esp32/espnow.rs](../cli/tests/esp32/espnow.rs).
