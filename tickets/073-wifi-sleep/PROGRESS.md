# 073 - Progress

Updated: 2026-12-25 03:40 UTC

## State

Code, docs and tests done. QEMU of this worktree built from its own
`downloads/esp32/qemu` (hooks changed, no patch changed). Example
`wifi_sleep.bin` built into the shared `downloads/examples/esp32s3/`.

## Next step

Merge dev, full run under the hold lock, merge.

## Decisions and assumptions

- 2026-12-25: QEMU reports every sleep change as its own line
  `sleep <t> <state>` (core function `lohuwika_emu_sleep`, ABI 1 without a
  new number), always, not only after `power 1`. Reason: R3; `power 1`
  always on would stop the run at every WAITI.
- 2026-12-25: deep sleep = `World::power_off` (072). Light sleep: the
  radio sends and hears nothing (Wi-Fi and Bluetooth LE); frames queued
  before the sleep wait, frames made during it are dropped; timers of the
  world go on. Source: ESP-IDF v6.1.1 `docs/en/api-reference/system/sleep_modes.rst`:
  "In Deep-sleep and Light-sleep modes, the wireless peripherals are
  powered down. ... Wi-Fi and Bluetooth connections are not maintained in
  Deep-sleep or Light-sleep mode, even if these functions are not called."
  So a sleep over the beacon timeout (6 s) ends the link with reason 200,
  seen by the firmware after the wake-up.

- 2026-12-25: the medium has no "deaf" tuning (`None` is every channel), so
  a sleeping node is not untuned: the medium still delivers and records
  frames, the node takes none (no ACK, no event).
- 2026-12-25: Bluetooth LE also stops in a light sleep (same ESP-IDF source).

## Rejected approaches

- `power 1` to QEMU always with Wi-Fi and dropping CPU states in the
  bridge: every WAITI would stop the run.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge` | all ok (wifi 35, abi 24, lib 139) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- sleep power wifi::` | 21 passed, 0 failed, 1 ignored |
| same 2 new firmware tests with QEMU without the new hooks (shared dev build) | both fail: "timeout" after "light 7000", no "wifi: disconnected 200" |

## Test changes

None.

## Open problems

None.
