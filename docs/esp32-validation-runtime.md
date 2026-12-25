# ESP32 and ESP32-S3 validation, part B: firmware at run time (emu#045)

What firmware sees at run time on the `esp32` and `esp32s3` targets, against
the real chip. Overview and parts A, C: [esp32-validation.md](esp32-validation.md).
Each claim has a test in `cli/tests/esp32/validation_runtime.rs`. Gaps: a test
that asserts today's emulator behaviour plus an `#[ignore = "gap: ..."]`
test with the real expectation (fails until fixed). Gap tickets: not filed
yet (numbers to assign, see [Gaps](#gaps)).

## Firmware `validate`

One source for both chips: `examples/components/lohuwika_validate`
(commands and output format in `include/lohuwika_validate.h`). Projects:

| Project | Image | Settings on top of `examples/<chip>/sdkconfig.defaults` |
|---|---|---|
| `examples/esp32/validate`, `examples/esp32s3/validate` | `downloads/examples/<chip>/validate.bin` | 240 MHz, PSRAM (quad; boots on without), app partition 1500 KiB, panic prints and halts, ESP-IDF logs off |
| `examples/esp32s3/validate/octal` | `downloads/examples/esp32s3/validate/octal.bin` | same, octal PSRAM (`*r8` S3 modules) |
| `examples/<chip>/validate/bootlog` | `downloads/examples/<chip>/validate/bootlog.bin` | same, ESP-IDF log level INFO in bootloader and app |

Built by `sh scripts/build-examples-esp32.sh`. Includes `lohuwika_mem`
([memory.md](memory.md)), so `--module` and `--mem-report` give the heap
report too.

- Output: `VAL <key> <value>` lines on UART0 (`esp_rom_printf`).
- After boot: `chip`, `reset_reason`, `app_main_us`, `app_main_ccount`,
  `cpu_ticks_per_us`, `ready 1`.
- Then one command per line on UART0 RX (GPIO3 / GPIO44): `heap`,
  `nvs <n>`, `wear <n>`, `isr_printf`, `isr_rom <n>`, `flood <n>`,
  `mixed <n>`, `compute`, `div0`, `wifi`. Each ends with
  `VAL <name>_done 1` unless it stops the CPU on purpose.
- Panic: `CONFIG_ESP_SYSTEM_PANIC_PRINT_HALT`: the session goes on after a
  panic. With the default (print, reboot) QEMU ends at the reset
  (`-no-reboot`, `EMU010`), after the panic text (emu#054).

Test client: sends commands as `uart` input. An early stop (a TX byte)
discards input bytes after it (protocol); the test sends them again.

## Results (2026-12-13, Docker `lohuwika-emu-build`, release build)

Commands:

```sh
sh scripts/build-examples-esp32.sh
cargo test --release --locked -p lohuwika-emu --test esp32 validation_runtime -- --test-threads 4
cargo test --release --locked -p lohuwika-emu --test esp32 validation_runtime -- --ignored   # gap tests: fail
```

Result: 15 passed, 10 ignored (gap tests). Since emu#055: 9 ignored (G7
fixed); count of passing tests not measured again here. Host time per test, median of
3 runs (one test alone): see [Time classes](#time-classes).

### 1. RAM, heap, PSRAM, flash size per module

Real chip: the heap gets only what the image, ROM data, FreeRTOS, cache and
IRAM code leave of the SRAM (ESP32 520 KiB, ESP32-S3 512 KiB). Test bounds
(assumption from ESP-IDF docs): total heap more than 200 KiB, at least
64 KiB below the SRAM; free after boot more than half of the total.

Bytes, `MALLOC_CAP_INTERNAL | MALLOC_CAP_8BIT`, after boot:

| Module (firmware) | heap total | free | largest block | malloc 1 KiB until NULL | SPIRAM heap | PSRAM | flash header / chip |
|---|---|---|---|---|---|---|---|
| esp32-s3-wroom-1-n4 | 363948 | 342896 | 278528 | 338944 (331 blocks) | 0 | none | 4 / 4 MiB |
| esp32-s3-wroom-1-n8r2 | 396715 | 342227 | 245760 | 338944 | 2097152 (2031616 in 64 KiB blocks) | 2 MiB | 4 / 8 MiB |
| esp32-s3-wroom-1-n16r8 (octal) | 396955 | 342467 | 245760 | 338944 | 8388608 (8323072) | 8 MiB | 4 / 16 MiB |
| esp32-wroom-32e-n16 | 298488 | 279424 | 147456 | 275456 (269 blocks) | 0 | none | 4 / 16 MiB |
| esp32-wroom-32e-n8r2 | 331255 | 278715 | 147456 | 275456 | 2097152 (2031616) | 2 MiB | 4 / 8 MiB |
| esp32-wrover-e-n4r8 | 331255 | 278715 | 147456 | 275456 | 4194304 (4128768) | 4 MiB of 8 | 4 / 4 MiB |

- Free heap after boot: ESP32-S3 65 % of the SRAM (342896 of 524288),
  ESP32 52 % (279424 of 532480). Pass, as on the chip.
- With PSRAM the internal heap total grows (+32 KiB S3, +32 KiB ESP32): ESP-IDF
  gives the internal memory reserved for PSRAM use back to the heap. The
  low-water mark at start is 32 KiB lower (PSRAM init).
- Heap exhaustion: `malloc` returns NULL, no crash, all memory back after
  `free` (free before = free after, exact). `malloc(0x7FFFFFF0)` NULL.
- Report (`--mem-report`): internal min free after the exhaustion
  1796 to 2628 bytes (S3); ESP32 39416 to 40296 bytes: the ESP32's
  32-bit-only IRAM heap (`MALLOC_CAP_INTERNAL`, not 8-bit) is not taken by
  the test. Same lines on a real board.
- `esp_flash_get_size` = image header (4 MiB) on every module, as on the
  chip; `esp_flash_get_physical_size` = module flash (JEDEC ID).
- ESP32 8 MiB PSRAM: firmware sees 4 MiB (himem not modelled; memory.md).
  Documented, not a gap of this suite.
- Negative: quad firmware on an octal module (`esp32-s3-wroom-1-n8r8`) and
  octal firmware on a quad module (`esp32-s3-wroom-1-n4r2`): PSRAM 0,
  boots on, report `heap: spiram none (firmware uses PSRAM, none found)`.
  As on the chip.

Tests: `heap_flash_and_psram_follow_the_module`,
`psram_of_the_other_mode_is_not_found`.

Every module of the chip matrix, bounds from the matrix, first and last
byte of each region: [esp32-memory-matrix.md](esp32-memory-matrix.md)
(emu#080).

### 2. Memory fill of `validate` (`lohuwika-emu mem`)

`lohuwika-emu mem downloads/examples/<chip>/build-validate/validate.elf --module <m>`
(validate includes Wi-Fi, NVS, esp_timer, PSRAM driver):

| Region | ESP32 (esp32-wroom-32e-n4) used / total | ESP32-S3 (esp32-s3-wroom-1-n8r2) used / total |
|---|---|---|
| DRAM | 33463 / 180736 (18.5 %) | - |
| IRAM | 92767 / 131072 (70.8 %) | 16384 / 16384 (100 %, cache) |
| DIRAM | - | 98146 / 341760 (28.7 %) |
| Flash Code | 462443 | 458392 |
| Flash Data | 64344 | 61828 |
| RTC FAST | 16 / 8192 | 40 / 8192 |
| RTC SLOW | 64 / 8192 | 36 / 8192 |
| App `factory` (1500 KiB) | 636128 / 1536000 (41.4 %) | 620384 / 1536000 (40.4 %) |

Flash chip: 4 MiB module 15 % (ESP32) and 8 MiB module 7.4 % (S3) for the
app image; NVS 24 KiB and phy_init 4 KiB partitions extra.

- Negative: ESP32-S3 ELF with an ESP32 module: `error EMU011: firmware '<elf>' is not for esp32`.
- Negative: ESP32 ELF with an ESP32-S3 module: `error EMU011: firmware '<elf>' is not for esp32s3`
  (was gap G7, fixed by emu#055: a linker region outside the module chip's
  memory types refuses the ELF).

Tests: `memory_fill_of_validate`,
`gap_mem_refuses_an_esp32_elf_for_an_esp32s3_module` (name kept from the gap).

### 3. NVS ("EEPROM") and flash wear

- `nvs 2000`: one key (`nvs_set_u32` + `nvs_commit`) written 2000 times:
  0 failures, last value 1999, 2 of 756 entries used. Virtual time
  1684 ms (ESP32) / 1685 ms (S3), about 0.8 ms per write (page erases
  included, emu#051).
- `wear 300`: phy_init sector (4 KiB) erased, written, read back 300 times:
  0 failures.
- Real chip: NOR flash sector endurance 100k erase cycles; NVS levels the
  wear over its pages (126 entries per 4 KiB page, 6 pages). One key
  rewritten every second wears a sector after about 100k x 126 x 5 writes
  = 2 years (estimate).
- **Wear limit (emu#050)**: each test sets the endurance itself:
  `serve --flash-endurance <cycles> [--flash-endurance-action warn|error]`.
  The first erase past the limit of a 4 KiB sector gives
  `warning EMU045: erase <n> of flash sector 0x<addr> exceeds the endurance of <cycles> cycles`
  (warn, once per sector, run goes on) or `error EMU046: ...` (error, session
  ends, exit 1). Data stay correct (no stuck bits modelled). Tests:
  `flash_endurance_warns_once_per_sector`, `flash_endurance_with_error_ends_the_session_with_emu046`,
  `flash_below_its_endurance_reports_nothing` (limit 20 and 100, 25 erases).
  Real limit 100k: set `--flash-endurance 100000`.
- **Erase time** (was gap G2, fixed by emu#051): a sector erase takes
  45.1 ms (ESP32) / 45.2 ms (S3) virtual; real typ. 45 ms, max 300 to 400 ms
  (`gap_sector_erase_takes_real_time`, name kept from the gap). 32 KiB
  120 ms, 64 KiB 150 ms. The flash reports busy (status bit 0) meanwhile.
  Page programs still take no extra time.

Test: `nvs_rewrites_and_sector_erases_keep_working` (`speed_slow`).

NVS after a reset, NVS full, random NVS sequence:
[esp32-memory-matrix.md](esp32-memory-matrix.md) (emu#080).

### 4. Interrupts and serial output

| Check | Real chip | Emulator | Result |
|---|---|---|---|
| `esp_rom_printf` in an esp_timer ISR, 10 x 1 ms | allowed, all lines | all 10 lines | pass |
| `printf` in an ISR | `abort()` (stdout lock in ISR), "abort() was called at PC 0x... on core 0", backtrace | same, then "CPU halted." | pass |
| `flood 500`: 500 bytes printf at once | all bytes, one frame (86.8 us) apart; printf blocks about 32 ms | all bytes, line span 44.0 ms; printf returns after 37.3 ms (ESP32) / 37.5 ms (S3) | pass (emu#052) |
| `flood 3000` | printf blocks, nothing lost | same | pass (emu#052) |
| `mixed 60`: ISR `!` every 1 ms, main prints 600 bytes | all bytes; about 40 `!` inside main's text (FIFO has room while printf waits) | all 60 `!` and 600 bytes; 49 `!` inside main's text; main printf 49.4 ms / 49.7 ms | pass (emu#052) |

G3, G4 closed by emu#052: the bridge times the bytes on the line, the UART
model shows the firmware the waiting bytes as the fill level of its 128 byte
TX FIFO (`qemu/patches/0019-uart-tx-fifo.patch`). Firmware that writes
without checking the fill level: 1024 bytes wait at most, `EMU015` beyond
(a chip loses the bytes).

Tests: `esp_rom_printf_in_an_isr_works`, `printf_in_an_isr_aborts`,
`printf_flood_inside_the_bridge_queue_is_line_timed`,
`printf_flood_past_the_bridge_queue_keeps_the_session`,
`isr_output_during_a_printf_flood_is_not_lost`; gaps
`gap_printf_flood_blocks_like_a_real_uart`,
`gap_printf_flood_of_3000_bytes_arrives`,
`gap_isr_output_interleaves_with_a_blocked_printf`.

### 5. Compute limits

| Check | Real chip | ESP32 target | ESP32-S3 target |
|---|---|---|---|
| `INT32_MAX + 1` (via uint32) | -2147483648 | same | same |
| `UINT32_MAX + 1` | 0 | same | same |
| `(float)16777217` | 16777216 | same | same |
| `1.0f / 0.0f` | inf, no trap | same | same |
| integer `1 / 0` | IntegerDivideByZero panic | "Guru Meditation Error: Core  0 panic'ed (IntegerDivideByZero). Exception was unhandled." | same |
| CPU clock (`esp_rom_get_cpu_ticks_per_us`) | 240 | 240 | 240 |
| CCOUNT over 10 ms | 2400000 | 2399989 (240.0 MHz) | 2399881 (240.0 MHz) |
| 20000 x float mul+add | FPU | 154772 cycles, 644 us | 153649 cycles, 640 us |
| 20000 x double mul+add | software | 2045205 cycles, 8522 us | 2122013 cycles, 8842 us |
| double / float | several times | 13.2 | 13.8 |
| 100000 x (addi + taken bnez) | >= 200000 cycles, >= 833 us | 805 us, 193167 cycles (2026-12-25; was 808 us) | 800 us, 192044 cycles (2026-12-25; was 808 us) |

- Timing: QEMU runs with `-icount shift=2`, 4 ns per instruction. Error
  bounds: [Instruction timing: error bounds](#instruction-timing-error-bounds).
- CCOUNT counts at the CPU clock the firmware selects on both targets
  (ESP32-S3: was gap G5, 40 MHz, fixed by emu#053; 40 MHz after a reset).
  Waits counted in cycles have their real length after the firmware raises
  the clock: the ESP32-S3 starts in about 32 ms instead of 41 ms.

#### Instruction timing: error bounds

Applies to `esp32` and `esp32s3` (emu#056, decision A of
[2026-12-20-056-instruction-timing](../decisions/closed/2026-12-20-056-instruction-timing.md)).
The emulator does not fix the timing. It only documents the bounds.

- Model: QEMU runs with `-icount shift=2`. Every instruction of any kind takes
  4 ns of virtual time. At 240 MHz that is 0.96 cycles per instruction.
- Test loop: 100000 passes of `addi` and a taken `bnez`, 200000 instructions
  (`loop_us` of the `compute` command).
- Emulator, measured 2026-12-25 (release build, 3 runs, same values each
  time): `esp32` 805 us (193167 cycles), `esp32s3` 800 us (192044 cycles).
  Section 5 of 2026-12-13 had 808 us on both.
- Chip: at least 833 us (200000 instructions x 1 cycle / 240 MHz). A real
  Xtensa LX6/LX7 needs at least 1 cycle per instruction, a taken branch more.
- So this loop runs at least 28 us (3.4 %, `esp32`) or 33 us (4.0 %,
  `esp32s3`) faster than on the chip.
- Not modelled: taken branches, FPU, memory and flash wait states, cache
  misses.
- No upper bound of the real time is known. Code with many branches, FPU
  operations or flash accesses can run much slower on the chip than here.
  Do not use the emulator for cycle-level timing.
- Valid: functional results, and relative costs from instruction counts
  (double/float about 13x).
- **Gap G8** stays open: `gap_instruction_timing_is_cycle_accurate` stays
  `#[ignore]`. `-icount shift=2` and the golden times do not change.

Tests: `integer_wrap_float_double_and_instruction_time`,
`cycle_counter_rate`, `gap_esp32s3_cycle_counter_runs_at_240_mhz` (name kept
from the gap), `en_reset_sets_the_cpu_clock_back`,
`integer_division_by_zero_panics`; gap
`gap_instruction_timing_is_cycle_accurate`.

### 6. Start sequence

`validate` (ESP-IDF logs off, as all examples):

| | ESP32 | ESP32-S3 |
|---|---|---|
| ROM banner | `ets Jul 29 2019 12:21:46` at 0.33 ms | `ESP-ROM:esp32s3-20210327` at 10.1 ms |
| Reset cause in the ROM banner | `rst:0x1 (POWERON_RESET),boot:0x13 (SPI_FAST_FLASH_BOOT)` | `rst:0x1 (POWERON),boot:0x8 (SPI_FAST_FLASH_BOOT)` |
| ROM text up to app_main | 435 bytes (banner, `load:`, `entry 0x400805e4`) | 361 bytes |
| First app_main line on the wire | 38.7 ms | 62.4 ms |
| `esp_timer_get_time()` at app_main | 756 us | 50758 us |
| `esp_reset_reason()` | 1 (`ESP_RST_POWERON`) | 1 |

Order checked: ROM banner, `rst:0x1 (POWERON`, `entry 0x`, `VAL chip`,
`VAL ready 1`; one boot only, no panic. Real chip: same order (assumption:
a QEMU start is a power-on). The ~51 ms of `esp32.rs` is the S3 time
without PSRAM init; with the PSRAM driver app_main comes later.

`validate/bootlog` (ESP-IDF default log level INFO):

- Bootloader and app start print about 2 KB; the log arrives complete and
  slows the boot by its line time, as on the chip (G4, closed by emu#052;
  was: `EMU015` before app_main)
  (`gap_boot_log_at_info_arrives_and_delays_app_main`).

Tests: `boot_order_reset_reason_and_time_to_app_main`,
`boot_log_at_info_keeps_the_session`.

### 7. Wi-Fi on `dev`

Wi-Fi model: emu#025, on another branch, not on `dev`.

| Call | Real chip | ESP32 target | ESP32-S3 target |
|---|---|---|---|
| `nvs_flash_init`, `esp_event_loop_create_default` | 0 | 0 | 0 |
| `esp_wifi_init` | 0 | 0 | 0 |
| `esp_wifi_set_mode(WIFI_MODE_STA)` | 0 | 0 | 0 |
| `esp_wifi_start` | 0 | panic: `assert failed: esp_phy_enable phy_init.c:294 (phy_module_has_clock_bits(PHY_INIT_MODEM_CLOCK_REQUIRED_BITS))` | never returns (1 s virtual), no output |

**Gap G9** (`gap_wifi_start_returns_ok`). Test: `wifi_start_on_dev`.

## Gaps

Ignored tests; run with `--ignored`, they fail until fixed.

| Id | Gap | Test |
|---|---|---|
| G1 (emu#050, closed) | was: no flash wear model. Now: limit per test, `EMU045` warning / `EMU046` error | `flash_endurance_*` tests (`speed_medium`) |
| G2 (emu#051, closed) | was: flash sector erase 0.1 to 0.2 ms instead of about 45 ms | `gap_sector_erase_takes_real_time` |
| G3 (emu#052, closed) | was: UART TX FIFO drains at once: printf never waits, ISR output not interleaved | `gap_printf_flood_blocks_like_a_real_uart`, `gap_isr_output_interleaves_with_a_blocked_printf` |
| G4 (emu#052, closed) | was: over 1024 bytes waiting for the UART line: `EMU015`, session ends, bytes lost (also ESP-IDF INFO boot log) | `gap_printf_flood_of_3000_bytes_arrives`, `gap_boot_log_at_info_arrives_and_delays_app_main` |
| G5 (emu#053, closed) | was: ESP32-S3 CCOUNT at 40 MHz, CPU at 240 MHz | `gap_esp32s3_cycle_counter_runs_at_240_mhz` |
| G6 (emu#054, closed) | was: panic with reboot: QEMU ended at the reset, the panic text still waiting for the line was lost. Now it goes out first | `panic_text_arrives_before_the_reboot_ends_the_session` (`speed_medium`, ESP32-S3) |
| G7 (emu#055, closed) | was: `mem` took an ESP32 ELF with an ESP32-S3 module. Now: `EMU011` | `gap_mem_refuses_an_esp32_elf_for_an_esp32s3_module` (`speed_medium`, not ignored) |
| G8 (emu#056, bounds documented) | not cycle accurate (`-icount shift=2`, 4 ns per instruction). Not fixed by decision; bounds: [Instruction timing: error bounds](#instruction-timing-error-bounds) | `gap_instruction_timing_is_cycle_accurate` |
| G9 (emu#025) | `esp_wifi_start` fails (no Wi-Fi model on `dev`) | `gap_wifi_start_returns_ok` |

## Time classes

Host time, median of 3 runs, test alone, Docker on the development PC:

| Test | s | Class |
|---|---|---|
| `boot_log_at_info_keeps_the_session` | 0.6 | medium (needs QEMU build, as all QEMU tests of `esp32.rs`) |
| `boot_order_reset_reason_and_time_to_app_main` | 1.4 | medium (same reason) |
| `memory_fill_of_validate` | 0.1 | medium (needs the example build, as `mem.rs`) |
| `gap_mem_refuses_an_esp32_elf_for_an_esp32s3_module` | 0.02 (emu#055, local release build, not Docker) | medium (same reason) |
| `printf_flood_inside_the_bridge_queue_is_line_timed` | 1.8 | medium (same reason) |
| `printf_flood_past_the_bridge_queue_keeps_the_session` | 1.5 | medium (same reason) |
| `psram_of_the_other_mode_is_not_found` | 1.6 | medium (same reason) |
| `esp_rom_printf_in_an_isr_works` | 2.0 | medium |
| `isr_output_during_a_printf_flood_is_not_lost` | 2.3 | medium |
| `cycle_counter_rate` | 2.5 | medium |
| `integer_wrap_float_double_and_instruction_time` | 2.8 | medium |
| `printf_in_an_isr_aborts` | 3.6 | medium |
| `integer_division_by_zero_panics` | 4.3 | medium |
| `heap_flash_and_psram_follow_the_module` | 4.3 | medium |
| `wifi_start_on_dev` | 15.0 | medium |
| `nvs_rewrites_and_sector_erases_keep_working` | 193.9 | slow |
