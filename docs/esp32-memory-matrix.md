# ESP32 and ESP32-S3: memory limits and NVS retention per matrix (emu#080)

The sizes of the chip matrix ([chip-matrix.md](chip-matrix.md)) hold in the
emulator on every module, and data in NVS survive a reset as on the chip.
Neither chip has EEPROM (`[storage] eeprom = false`): firmware stores data
in NVS in flash. Tests: `cli/tests/esp32/memory_matrix.rs`. Result
(2026-12-25): all checks pass on all 20 modules; no gap found.

## Firmware `memory`

One source for both chips: `examples/components/lohuwika_memory`
(commands and output format in `include/lohuwika_memory.h`). Built by
`sh scripts/build-examples-esp32.sh`:

| Project | Image | For |
|---|---|---|
| `examples/esp32/memory` | `downloads/examples/esp32/memory.bin` | all `esp32` modules (quad PSRAM; boots on without) |
| `examples/esp32s3/memory` | `downloads/examples/esp32s3/memory.bin` | `esp32s3` modules without PSRAM or with quad PSRAM |
| `examples/esp32s3/memory/octal` | `downloads/examples/esp32s3/memory/octal.bin` | `esp32s3` modules with octal PSRAM (`*r8`) |

Partition table `examples/<chip>/memory/partitions.csv`: `nvs` 24 KiB at
0x9000 (as the ESP-IDF default table and `[storage]
default_partition_bytes`), `phy_init`, `factory` 1 MiB, data partition
`memtest` from 0x3F0000 to the end of the 4 MiB image.

The firmware writes `lohuwika_memory_pattern(addr)` and sends back what it
reads. The host computes every expected byte, digest and bound again.

## Checks

| Req | Test | Class | What the host checks |
|---|---|---|---|
| R1 | `boundaries` | slow | every module: internal heap (`MALLOC_CAP_INTERNAL \| MALLOC_CAP_8BIT`) and PSRAM taken in largest-block pieces until none is left, first and last byte of each piece; first and last byte of `memtest`; last byte of the module flash (`esp_flash` size raised to the physical size). Every byte equals the pattern; the pieces hold at least 80 % of the free internal heap and all but 64 KiB of the PSRAM heap |
| R1 | `boundaries_detect_wrong_pattern` | medium | negative: one byte flipped in the host copy (internal, psram, flash, flash_end) fails with `<module>: <region>: byte 0x.. at 0x<addr>, written 0x..` |
| R2 | `heap_limit` | slow | every module: internal total more than 204800 bytes and at most SRAM - 65536; PSRAM total from mappable - 65536 to mappable (mappable: module PSRAM, at most `psram_map_mib`); `malloc(largest)` works, `malloc(total + 1)` is NULL |
| R2 | `heap_limit_detects_a_wrong_matrix` | medium | negative: temporary matrix with SRAM halved, and one with the PSRAM of `esp32-s3-wroom-1-n8r2` doubled: fail naming module, measured and matrix size |
| R3 | `nvs_survives_reset` | medium | u32 and a 6000 byte blob (longer than one 4 KiB page: crosses a sector) equal before and after an EN reset; NVS partition and entry count as in `[storage]` |
| R3 | `nvs_detects_lost_key` | medium | negative: partition erased between the runs: `ESP_ERR_NVS_NOT_FOUND` (0x1102) for both keys |
| R4 | `nvs_full` | slow | 64 byte blobs until `ESP_ERR_NVS_NOT_ENOUGH_SPACE` (0x1105); all older keys equal, the failed key not found; again after an EN reset; no crash |
| R5 | `nvs_random_sequence_repeats_with_its_seed` | medium | 200 random set/get/erase operations on 16 keys, twice with the same seed: every result as the host model, also the state after an EN reset |
| R5 | `nvs_random_sequence_changes_with_the_seed` | medium | negative: seed + 1 gives another sequence, which passes too |
| edge | `boundaries`, `heap_limit`, `boundaries_detect_wrong_pattern` | | a module without PSRAM in the matrix counts as "not present", never as pass: `memory: <chip>: <n> modules, psram <p> pass, <k> not present` |

Seed: 80; `LOHUWIKA_EMU_MATRIX_SEED` (1 to 2147483647, as emu#079)
overrides it. The test prints `memory matrix seed <n>`.

Reset: EN low for 1 ms, then high. QEMU keeps its flash over the reset
(power stays). A new `serve` starts from the image file again (writes stay
in QEMU, `snapshot=on`): that is a new flash, as after flashing the image.

## Results (2026-12-25, local release build)

| Module | internal total | largest block | PSRAM total |
|---|---|---|---|
| esp32-wroom-32e-n4, n8, n16 | 308424 | 163840 | none |
| esp32-wroom-32e-n4r2, n8r2, n16r2 | 341191 | 163840 | 2097152 |
| esp32-wrover-e-n4r8, n8r8, n16r8 | 341191 | 163840 | 4194304 (4 of 8 MiB mapped) |
| esp32-s3-wroom-1-n4, n8, n16, esp32-s3-mini-1-n8 | 406044 | 327680 | none |
| esp32-s3-wroom-1-n4r2, n8r2, n16r2, esp32-s3-mini-1-n4r2 | 438811 | 294912 | 2097152 |
| esp32-s3-wroom-1-n4r8, n8r8, n16r8 | 439067 | 294912 | 8388608 |

Bounds of R2: `esp32` 204800 < total <= 466944, `esp32s3` 204800 < total
<= 458752. The `memory` firmware has no Wi-Fi, so its heap is larger than
that of `validate` ([esp32-validation-runtime.md](esp32-validation-runtime.md), 1).

NVS full: 155 blobs of 64 bytes on both chips, then 0x1105; 621 of 756
entries used (6 pages of 126 entries, one page kept free).

## Time classes

Host time, median of 3 runs, test alone, release build:

| Test | s | Class |
|---|---|---|
| `host_pattern_and_model_are_fixed` | 0.0 | fast |
| `heap_limit_detects_a_wrong_matrix` | 8.3 | medium |
| `nvs_survives_reset` | 13.4 | medium |
| `nvs_detects_lost_key` | 21.2 | medium |
| `boundaries_detect_wrong_pattern` | 22.4 | medium |
| `nvs_random_sequence_changes_with_the_seed` | 30.1 | medium |
| `nvs_random_sequence_repeats_with_its_seed` | 38.7 | medium |
| `nvs_full` | 65.5 | slow |
| `heap_limit` | 124.0 | slow |
| `boundaries` | 154.3 | slow |

ESP32 NVS flash work runs about 100 times slower than real time on the
host (ESP32-S3: about 7 times). The tests advance in slices of 2 ms of
virtual time, so one `advance` stays below its 10 s wall-clock limit.
