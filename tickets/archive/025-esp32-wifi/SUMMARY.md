# 025 - Summary

- Result: done. `esp32` and `esp32s3` firmware with the unchanged
  `esp_wifi` API joins simulated access points on the radio medium
  (`serve --radio <cosim.toml> [--radio-node <id>]`): scan, open and
  WPA2-PSK station, soft-AP, ESP-IDF events and disconnect reasons, DHCP,
  user-mode NAT to host TCP/UDP. Example `examples/esp32s3-wifi-http/`
  fetches a page from a host server on both chips.
- Merged into: dev (by the main session)
- Version impact: Y
- Last complete progress: `PROGRESS.md` on the ticket branch (`912d699`),
  replaced by this summary.

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | Shim component named `esp_wifi` (`examples/components/esp_wifi/`) replaces ESP-IDF's; it compiles IDF's `wifi_default.c`, `wifi_netif.c`, `wifi_default_ap.c` by path and uses IDF's headers and Kconfig | Ticket default. Source-level API and netif glue unchanged, no Wi-Fi blob, no IDF file copied. Spike: only `esp_wifi_*`, `esp_wifi_internal_*`, `WIFI_EVENT`, `g_wifi_osi_funcs` were missing. |
| 2026-12-11 | The 802.11 MAC (scan, auth, assoc, 4-way handshake, ACK/retries, rates, beacon timeout) and the access points run in the bridge (Rust, `bridge/src/wifi/`); the shim only forwards API calls and Ethernet frames | All logic deterministic and testable without QEMU (`bridge/tests/wifi.rs`); the firmware side stays small. |
| 2026-12-11 | No real WPA2 cryptography: EAPOL-Key MIC from an FNV hash of passphrase and nonces, plain data frames | Enough for right/wrong passphrase (R1 edge case); real CCMP would add crypto code without test value. |
| 2026-12-11 | Wrong PSK: access point sends M1 four times 1 s apart, then deauth; station reports reason 15 (`4WAY_HANDSHAKE_TIMEOUT`) | What ESP32 hardware reports for a wrong passphrase. |
| 2026-12-11 | NAT: the access point address is the host's 127.0.0.1, other addresses are themselves; TCP go-back-N with 200 ms RTO, UDP flows idle 30 s | Like slirp's 10.0.2.2; lets the example reach a host test server with a fixed firmware URL. |
| 2026-12-11 | TAP bridge not supported: warning `EMU070 wifi host bridge unavailable: TAP is not supported, use bridge = "nat"`, radio part runs | Ticket edge case; TAP needs root and is not portable. |
| 2026-12-11 | Firmware link: mailbox device `lohuwika-wifi` at the chip's Wi-Fi MAC address (ESP32 0x3ff73000, ESP32-S3 0x60033000), interrupt source 0, created at run time by `-object lohuwika-emu,id=lohuwika,wifi=on` | No change to the machine files of other tickets; patch 0013 (was 0012, renumbered at the merge of emu#050) only adds the file to `hw/misc/meson.build` and the QAPI property `wifi`. |
| 2026-12-11 | Hook ABI: `lohuwika_emu_wifi_tx`, `lohuwika_emu_wifi_rx_handler` added to ABI 1 without a new number; core line `wifi <ps> <hex>` both ways, every firmware message stops the run | Additive, same rule as emu#023/emu#040. |
| 2026-12-11 | One emulator per `serve`; other `[[radio.node]]` entries stay silent. `--radio-node` picks the node, default the only one | Two endpoints on one medium need a shared medium process (not in this ticket). |
| 2026-12-11 | New codes: `EMU071` warning (firmware message not understood), `EMU072` (`--radio` option use) | Inside the reserved EMU070 to EMU079. |
| 2026-12-12 | Merge of `dev` (emu#022, #038 to #040, #044): `Qemu::start(chip, firmware, module, wifi)`; `--module` and `--radio` combine; the `lohuwika_mem` report watch also sees UART stops of Wi-Fi runs; core keeps `rx` and `wifi` queues, `wifi` after pins and UART bytes of the same time | Both features on one endpoint; no behaviour change for either side. |
| 2026-12-13 | `wifi::speed_medium` gated by `#[cfg(target_os = "linux")]`, imports inside the module | CI failed on macos-15, windows-2025 (`EMU008`, no QEMU there); same convention as `classic`, `mem` (R10 of emu#006); fast `radio_option_errors` still runs everywhere. Not a skip: the other QEMU tests do the same. |
| 2026-12-13 | Merge of `dev` (emu#045, #050, cleanup 057 ticket) and of `ticket/028-power-state-events`: 025 sits on top of 028. Patch renumbered 0012 -> 0013 (dev's 0012 = flash erase count); 0013 now applies after 0010 (same `hw/misc/meson.build` line, `lohuwika_emu_cpu.c` kept) | Keep both sides: `Qemu::start(chip, firmware, module, wifi, endurance)`; core lines `wifi`, `power`, `endurance`; ABI `lohuwika_emu_wifi_*` and `lohuwika_emu_power`; `build-qemu.sh` copies `lohuwika_emu_cpu.c` and `lohuwika_wifi.c`. |
| 2026-12-13 | mem and validate projects list `components/lohuwika_mem` and `components/lohuwika_validate` instead of `components/` | With the whole folder the `esp_wifi` shim replaced ESP-IDF's in `validate` (panic at the mailbox 0x3ff73000 without `--radio`); same component set as on dev. |

## Rejected approaches

- Real ESP-IDF Wi-Fi blob with a modelled MAC/PHY register set: closed
  hardware interface, large, not deterministic to model.
- MAC in the firmware shim (C): harder to test and to keep deterministic.

## Tests

After the merge of `dev` (`2769948`), Linux:

| Command | Result (summary line) |
|---|---|
| `sh scripts/build-qemu.sh` (patches 0001 to 0009, 0011, 0012) | built |
| `sh scripts/build-examples-esp32.sh` (container) | all images, esp32s3 9, esp32 7 |
| `cargo test --workspace --release --locked --no-fail-fast` | 367 passed, 54 failed (see below) |
| `cargo test --release -p lohuwika-emu --test esp32` | 77 passed (`wifi::` 5), 1 failed (see below) |
| `cargo fmt --all --check`, clippy 1.100 `-D warnings` in Docker | clean |

Failures not from this ticket or the merge: `avr` 26, `stm32` 17, `rtl` 10
(simavr, Renode, Verilator not built here: `EMU008`). `mem_equals_idf_size`:
IDF venv from the container (Python 3.12), host Python 3.14 finds no
`esp_idf_size`; passes in the container.

After the merges of dev `1f80c4d` and 028 (`588c24a`), 2026-12-13/14,
Linux, own `downloads` (container builds):

| Command | Result (summary line) |
|---|---|
| `sh scripts/build-qemu.sh` (patches 0001 to 0013) | built |
| `sh scripts/build-examples-esp32.sh` | esp32s3 13 images, esp32 9 (with `power`, `validate`, `wifi_http`) |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 30 binaries, 348 passed, 0 failed, 4 ignored |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- speed_medium` | 81 passed; 1 failed; 9 ignored (gaps of emu#045); `wifi::` 4 of 4, 028 power 3 of 3 |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |

Failure: `mem_equals_idf_size` only (host Python, see above). avr, stm32,
rtl `speed_medium` not run (no simavr, Renode, Verilator here).
macos-15, windows-2025: not run locally; expected from the gate, CI
must confirm.

## Test changes

- TC-025-1: `bridge/tests/radio.rs` `config_errors_name_line_and_reason`:
  case `[[radio.ap]]` (unknown table) is now `[[radio.sta]]`; emu#025 R2
  makes `[[radio.ap]]` a known table.
- TC-025-2: `cli/tests/cli.rs` `help_shows_every_command`: help gets two
  lines for `serve --radio` (emu#025 R2).

## Not verified, open points

- `gap_wifi_start_returns_ok` (emu#045, ignored "gap emu#025") stays
  ignored: `validate` uses ESP-IDF's real `esp_wifi` (blob), not the
  shim; closing that gap needs the shim in `validate` and `--radio` in
  the test. Follow-up ticket.

- Two emulators on one medium through `serve` (ESP32 AP with ESP32 STA):
  only in the library (`World`), not end-to-end.
- Test server port 18080 is fixed in the example firmware; the e2e tests
  need it free.
- Throughput numbers are not compared with hardware.
