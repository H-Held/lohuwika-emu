# 028 - Summary

- Result: message `power` (LoHuWiKa DRAFT.md 9.14) from all endpoints with a
  CPU: simavr (ATmega328P), Renode (STM32F4, STM32G0), QEMU (ESP32-S3,
  ESP32), scripted target. Endpoint sends `power` only when agreed, holds a
  change after the horizon with its time. Example firmware and trace tests
  per target; `docs/power.md`.
- Merged into: `ticket/028-power-state-events` (origin/dev merged in);
  not pushed.
- Version impact: Y
- Last complete progress: commit `a33a129`, `tickets/028-power-state-events/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-11 | simavr and Renode always report changes, the endpoint drops them without agreed `power`; QEMU reports only after the line command `power 1` | one filter in the endpoint; WAITI of the FreeRTOS idle task comes every tick and would stop every run |
| 2026-12-11 | Reset state (`t` 0) comes from the Rust adapter (`LineChild::report_first`), not from the emulator | the first stop of every emulator run stays unchanged (older tests, `ready` handshake) |
| 2026-12-11 | `clock_hz` only on running states (`active`, `run`); missing when not modelled (ESP32, STM32 on HSE) | DRAFT 9.14 makes it optional; never invent a value |
| 2026-12-11 | `rtl_verilator` offers no `power` | no CPU |
| 2026-12-11 | simavr: SE bit ignored, peripherals keep running in all sleep modes | simavr limits; time of the state = cycle of SLEEP |
| 2026-12-11 | Renode: PWR/RCC from bus write watchpoints, CPU stays 16 MIPS; WFI time from the executed instructions | Renode has no PWR model and calls the WFI hook at the next quantum (100 us) |
| 2026-12-11 | ESP32-S3: only WAITI idle/active and the CPU clock; no light/deep sleep | Espressif QEMU has no RTC_CNTL sleep, `esp_light_sleep_start` would hang; C3 checked with WAITI and the clock change |
| 2026-12-11 | ESP32-S3 clock registers keep reading reset values; the clock is shadowed from the writes (field taken when it differs from reset; source also when no divider changed) | changing reads would change the boot path of ESP-IDF (PLL setup) in all tests |
| 2026-12-11 | Only core 0 reported (domain `cpu`) | one CPU domain in the draft examples; APP core mostly idle |
| 2026-12-11 | Trace files in `cli/tests/traces/*.power`, text lines | emu#012 trace format not implemented yet |
| 2026-12-11 | `lohuwika_emu_power` added to hook ABI 1 without a new number | additive, like the inputs of emu#023 |
| 2026-12-11 | Radio states (R2 `radio`) not reported | 024 to 027 have no radio state in the emulators yet |
| 2026-12-12 | ESP32-S3 trace: app times (messages 6 to 9) are `*` (any time, state exact, times must not go down); checked against the firmware UART time stamps (C3, C10) | CI build of the example was 20 ns off at message 6 (`40915732000` vs `40915752000`); boot times (ROM, bootloader) stay exact. New tests `trace_check` (positive, negative) |

## Rejected approaches

- Renode `AddHookAtWfiStateChange` time as is: it is the quantum start,
  up to 100 us late.
- ESP32-S3 example with `esp_light_sleep_start`: hangs in QEMU.
- Initial `power 0` line from simavr: broke the first stop of older tests.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test -p lohuwika-emu-bridge` | ok, 0 failed |
| `cargo test -p lohuwika-emu --test avr` | 27 passed, 0 failed |
| `cargo test -p lohuwika-emu --test esp32 power` / `blink_reports_waiti` | 4 passed, 0 failed |
| `cargo test -p lohuwika-emu --test stm32` (power tests) | passed |
| `cargo test --workspace --release --locked --no-fail-fast` after the merge of origin/dev (host load 50 to 80 on 12 cores) | 340 passed, 22 failed: 10 rtl (EMU008, no verilator in this worktree), 8 Renode (step timeout / no connection in 120 s), 4 ESP32 classic (step timeout) |
| `cargo test --release -p lohuwika-emu --test esp32 classic:: -- --test-threads=2` | 17 passed, 0 failed |
| `cargo test --release -p lohuwika-emu --test stm32 -- --test-threads=2` (load 25 to 43) | 22 passed, 3 failed: blink 100 ms horizons hit the 10 s step timeout |
| `cargo fmt --all --check`, Docker clippy Rust 1.100 `-D warnings` | ok, CLIPPY 0 |

After the merge of origin/dev `1f80c4d` (emu#044, #045, #050, cleanup 057
ticket) on 2026-12-13, Linux. Conflicts: both sides kept (`power` and
`endurance` line commands, `PowerEvent` and `FlashEndurance` exports, ABI
tests of both, example lists with `power` and `validate`). Patch 0010 kept its number: dev added 0011 and 0012.

| Command | Result (summary line) |
|---|---|
| `sh scripts/build-qemu.sh` (patches 0001 to 0012, container) | built |
| `sh scripts/build-examples-esp32.sh` (container) | esp32s3 12 images (with `power`), esp32 8 |
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | 29 binaries, 319 passed, 0 failed, 4 ignored |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- speed_medium` | 77 passed; 1 failed; 9 ignored (gaps of emu#045) |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |

`mem_equals_idf_size` failed only from the host: the ESP-IDF venv is from
the container, host Python finds no `esp_idf_size` (same as in emu#025).
avr, stm32, rtl `speed_medium` not run after this merge (no simavr,
Renode, Verilator here).

## Test changes

- TC-028-1: `bridge/tests/protocol.rs` message count 14, scripted target
  offers `power`.
- TC-028-2: `serve` helpers of avr, stm32, esp32, esp32/classic tests
  expect `power` in the endpoint capabilities.
- TC-028-3: `cli/tests/traces/esp32s3_power.power` (new in this ticket):
  app times as `*`, `check_power_trace` accepts `*` and rejects falling
  times; reason in Decisions (2026-12-12).

## Not verified, open points

- Renode blink tests (one `advance` of 100 ms or more) hit the 10 s step
  timeout at host load 25+; at load 50 the old `LoHuWiKaEndpoint.cs` took
  7.1 s and the new one 8.7 s for 100 ms (one sample each, noisy). Rerun
  the STM32 suite on a quiet host before the merge into dev.
- rtl tests not run (no verilator in this worktree); rtl is unchanged.
- Radio states (`domain` `radio`) after 024 to 027 have emulator support.
- ESP32-S3 light/deep sleep needs an RTC_CNTL sleep model in QEMU.
