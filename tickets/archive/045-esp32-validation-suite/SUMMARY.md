# 045 - Summary

- Result: done. ESP32 and ESP32-S3 checked against an own datasheet table
  (pins, modules, memory sizes) and at run time (heap, memory fill, NVS,
  ISR + printf, compute limits, boot, Wi-Fi). Electrical faults in
  LoHuWiKa#135. 11 gaps found, tickets 046 to 056 (+ 025 Wi-Fi); 050 done here.
- Merged into: dev
- Version impact: Z (tests, example firmware, docs)
- Last complete progress: commit `6e25a43`, `tickets/045-esp32-validation-suite/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-13 | Electrical faults (hot plug, back-powering, ADC overvoltage, EN ramp) in LoHuWiKa#135 | The emulator has no voltages; the circuit engine has. |
| 2026-12-13 | Gaps as `#[ignore = "gap emu#NNN: ..."]` plus a test of today's behaviour | CI stays green, gap stays visible and has a ticket. |
| 2026-12-13 | Reference table own work from the public datasheet pin lists, numbers only | No copied datasheet text (AGENTS.md). |
| 2026-12-13 | ESP32 GPIO20 kept, ESP32 PSRAM modules take GPIO16/17 (assumed) | ESP-IDF valid mask; module datasheets. Recorded in docs/esp32-validation.md. |
| 2026-12-13 | 050 (flash wear) done on this branch | Requested by Lucas the same day; touches the files of 045. |

## Rejected approaches

- Wear test with 100100 real erases (gap test): about 17 h per run; replaced by the per-test limit of 050.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge` | all ok (lib `84 passed; 0 failed; 4 ignored`, abi `11 passed`) |
| `cargo test --release --locked -p lohuwika-emu --test esp32` | `ok. 97 passed; 0 failed; 9 ignored` (493.64 s) |
| `cargo test --release --locked -p lohuwika-emu --test cli --test serve` | all ok |
| same with `-- --ignored` for the gap tests | each fails with its gap assertion |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |

All in Docker (Ubuntu 24.04, rustup stable), QEMU and examples built by the scripts. After merging `origin/dev` only `tickets/` changed: no new run (WORKFLOW.md).

## Test changes

None in 045 (new tests only). TC-050-1 belongs to 050.

## Not verified, open points

- AVR, STM32, RTL test binaries not run (emulators not built here); CI runs them.
- Windows build not run.
- `cargo deny check` not run (not installed).
