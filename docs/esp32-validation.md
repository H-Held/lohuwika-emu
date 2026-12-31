# ESP32 and ESP32-S3 validation suite (emu#045)

What the `esp32` and `esp32s3` targets do like the real chip, what not.
Each claim has a test. Gaps: own bug tickets, tests with
`#[ignore = "gap emu#NNN: ..."]` (run: `cargo test -- --ignored`, they fail
until fixed).

Parts:

| Part | Where | Doc |
|---|---|---|
| A: pin functions, module vs bare chip, module sizes | `bridge/src/qemu_reference.rs` (fast), `cli/tests/esp32/validation_pins.rs` (medium, QEMU) | this file |
| B: firmware at run time: heap, memory fill, NVS wear, ISR + serial, compute limits, start-up, Wi-Fi | `examples/esp32*/validate`, `cli/tests/esp32/validation_runtime.rs` | [esp32-validation-runtime.md](esp32-validation-runtime.md) |
| A2: every function of the chip matrix on every pin, measured from outside (emu#079) | `examples/<chip>/matrix`, `cli/tests/esp32/matrix.rs` | [esp32-matrix-run.md](esp32-matrix-run.md) |
| Memory limits and NVS retention per module of the chip matrix (emu#080) | `examples/esp32*/memory`, `cli/tests/esp32/memory_matrix.rs` | [esp32-memory-matrix.md](esp32-memory-matrix.md) |
| C: power-on and electrical faults (hot plug, back-powering, ADC overvoltage, brown-out, Wi-Fi current peak) | LoHuWiKa repo, ticket LoHuWiKa#135 | LoHuWiKa `docs/esp32-power-faults.md` |

Electrical faults are part C on purpose: the emulator runs firmware, it has
no voltages. The circuit engine (LoHuWiKa) has them.

## Sources and assumptions

- Reference table: own table from the pin lists of the public Espressif
  datasheets (ESP32 Series, ESP32-S3 Series, ESP32-WROOM-32E, ESP32-WROVER-E,
  ESP32-S3-WROOM-1). Not copied; numbers only.
- GPIO20 on ESP32: pad only in the ESP32-PICO-V3 package. ESP32 Series
  Datasheet v5.3 (Table 2-1, section 4.8.1) lists 34 GPIOs without it.
  Since emu#078 the table, the chip matrix and the target leave it out
  (`P0002`); ESP-IDF's valid GPIO mask still has it.
- ESP32 modules with PSRAM: ESP32-WROVER-E uses GPIO16 and GPIO17
  (datasheet v2.4, Table 3: pins 27, 28 NC); ESP32-WROOM-32E `r2` uses only
  GPIO16 (datasheet v2.1, Table 3 note 3). Until emu#078 both were assumed
  to use GPIO16 and GPIO17.
- ESP32-S3 modules: GPIO27 to GPIO32 = SPI flash bus. GPIO26 (SPICS1) is
  the PSRAM chip select: taken only with PSRAM; free on ESP32-S3-MINI-1-N8
  (datasheet v1.7, Table 3-1 note b). Octal PSRAM (`r8`) also takes GPIO33
  to GPIO37. Module pads that are not led out (ESP32 GPIO37, GPIO38 on
  WROOM-32E and WROVER-E; ESP32-S3-WROOM-1 GPIO33, GPIO34) are listed in the
  chip matrix (`not_led_out`); the target still offers them.
- "Bare chip" = `serve` without `--module`: flash = image size, no PSRAM
  (docs/memory.md). The module table has no bare-chip lines (ESP32-S3,
  ESP32-S3FN8, ESP32-S3R8, ESP32-D0WD-V3); with QEMU they behave as "no
  module" plus flash size. Assumed sufficient; no own lines added.
- ADC2 on ESP32 is not usable while Wi-Fi runs: with the `esp_wifi` shim
  `adc_oneshot_read` returns `ESP_ERR_TIMEOUT` ([adc.md](adc.md), emu#075).
- Pin tests check what the endpoint offers (`hello` pins and modes,
  `pinmap` errors), not electrical behaviour.

## Results (2026-12-13, Docker Ubuntu 24.04, release build)

Fast reference tests: `cargo test --release --locked -p lohuwika-emu-bridge --lib reference`

```text
test result: ok. 18 passed; 0 failed; 2 ignored; 0 measured; 99 filtered out
```

With `-- --ignored`: the 2 gap tests fail, as expected.

| Check | Real chip | Target | Result |
|---|---|---|---|
| GPIO pad set ESP32 | 0-19, 21-23, 25-27, 32-39 (20: PICO only, emu#078) | same | pass |
| GPIO pad set ESP32-S3 | 0-21, 26-48 | same | pass |
| Missing pads refused (ESP32 20, 24, 28-31, 40+; S3 22-25, 49+) | do not exist | `P0002 unknown pin` | pass |
| Output driver | all but ESP32 GPIO34-39 | same, `P0010 ... is input-only` | pass |
| UART default pins | ESP32 1/3, 10/9, 17/16; S3 43/44, 17/18 | same | pass |
| Strapping ESP32-S3 | 0, 3, 45, 46 | same, latched at `EN` | pass |
| `EN` ESP32-S3 | input, no output | same | pass |
| Module sizes (flash, PSRAM, SRAM 520/512 KiB, RTC 8+8 KiB) | per name | same, 20 modules | pass |
| Every flash size 4/8/16 MiB x PSRAM 0/2/8 MiB per chip | exists | selectable | pass |
| PSRAM mode | ESP32 quad only; S3 r8 octal | same | pass |
| ESP32 8 MiB PSRAM | 4 MiB mapped, rest himem | 4 MiB | pass (himem not modelled) |
| Every GPIO is an input | yes | same: `in` on every pad, level in `GPIO_IN`/`GPIO_IN1` and GPIO interrupts | pass (emu#046 closed) |
| ADC channels (ESP32 18, S3 20) | `adc` | same, one-shot conversions ([adc.md](adc.md)) | pass (emu#047 closed) |
| DAC (ESP32 GPIO25, 26), touch | yes | same: static DAC output, two touch counts ([dac-touch.md](dac-touch.md)) | pass (emu#074 closed) |
| ESP32 `EN`, strapping 0, 2, 5, 12, 15 | yes | same, latched at `EN` | pass (emu#048 closed) |
| Module flash/PSRAM pins not usable | taken by module | no mode offered, `P0010 ... is used by the flash of module ...` | pass (emu#049 closed) |
| Pads without module pin not usable | no module pin | no mode offered, `P0010 ... has no pin on module ...` | pass (emu#085 closed) |

"Pins with functions they must not have": checked negative for every pin:
no `out` on input-only pads, no `adc` outside ADC channels, no pin outside
the pad set (`no_pin_offers_a_mode_the_chip_cannot_have`), no mode on a pin
the module takes (`module_refuses_its_flash_and_psram_pins`).

QEMU tests: `cargo test --release --locked -p lohuwika-emu --test esp32 validation_pins`
```text
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 119 filtered out; finished in 9.65s
```

All 20 modules start with `blink`; their pin list equals the bare chip, without
modes on the flash and PSRAM pins.

## All gaps of the suite

| Ticket | Gap | Part |
|---|---|---|
| emu#046 (closed) | was: GPIO input only on `EN`, strapping, UART RX. Now every pad | A |
| emu#047 (closed) | was: no ADC. Now one-shot ADC; DMA, S3 calibration, ADC2 with Wi-Fi: emu#075 | A |
| emu#074 (closed) | was: no DAC, no touch. Now static DAC output and touch counts; cosine, DMA and touch interrupts not modelled | A |
| emu#048 (closed) | was: ESP32 without `EN` and strapping | A |
| emu#049 (closed) | was: module flash/PSRAM pins still offered. Now: no mode, `P0010` | A |
| emu#050 | done here: `--flash-endurance <cycles>` per test, `EMU045` warning or `EMU046` error (data errors not modelled) | B |
| emu#051 (closed) | was: flash erase ~0.1 ms instead of ~45 ms | B |
| emu#052 (closed) | was: UART TX never blocks; >1024 bytes queued = `EMU015` | B |
| emu#053 (closed) | was: ESP32-S3 CCOUNT 40 MHz instead of 240 MHz | B |
| emu#054 (closed) | was: panic text lost at reboot | B |
| emu#055 | `mem` takes ESP32 ELF with S3 module | B |
| emu#056 (closed) | 4 ns per instruction, not cycle accurate. Not fixed (decision A); error bounds in `docs/esp32-validation-runtime.md` | B |
| emu#025 | Wi-Fi: `esp_wifi_start` fails on `dev` (in progress) | B |
| emu#086 (closed) | was: open input with the internal pull-up read 0 (every ESP32-S3 pad, ESP32 RTC IO pads) | A2 |
| emu#087 (closed) | was: open-drain output high did not release the line | A2 |
| emu#088 (closed) | was: no I2C signals on the pins | A2 |
| emu#089 (closed) | was: SPI2 master transfers never ended, no signals on the pins | A2 |
| emu#090 (closed) | was: ESP32 UART pins not through the GPIO matrix | A2 |
| LoHuWiKa#070 | no part ratings: abs-max limits are `.check` lines in the netlist; no damage model | C |
