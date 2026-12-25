# 080 - Summary

- Result: done. Firmware `examples/<chip>/memory` (component
  `examples/components/lohuwika_memory`, octal build `examples/esp32s3/memory/octal`)
  and tests `cli/tests/esp32/memory_matrix.rs`: on all 20 modules of the
  matrix the RAM, PSRAM and flash boundaries hold the pattern and the heap
  totals stay inside the matrix bounds; NVS keeps data over an EN reset,
  reports `ESP_ERR_NVS_NOT_ENOUGH_SPACE` when full without losing keys, and
  follows a seeded random sequence. No gap found, so no gap ticket. Doc
  `docs/esp32-memory-matrix.md`. No emulator change.
- Merged into: dev
- Version impact: Z (examples, tests, docs; ticket said none, the changelog needs an impact)
- Last complete progress: commit `ec046c6`, `tickets/080-memory-nvs-matrix/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | Own firmware `memory`, not more commands in `validate` | `validate.bin` is shared by running tests of other worktrees; R1 needs an own partition table (data partition `memtest` up to the end of the 4 MiB image) |
| 2026-12-25 | R1 also writes the last byte of the module flash (`esp_flash` size raised to the physical size) | "for each module": the partition alone ends at 4 MiB on every module |
| 2026-12-25 | R1 takes the whole heap in largest-block pieces, first and last byte of each | Covers every heap region, not one block; aliasing shows because all bytes are written before any is read |
| 2026-12-25 | Reset = EN low 1 ms (QEMU keeps its flash); no `serve` restart | A new `serve` starts from the image file again (`snapshot=on`), like flashing the image: not a retention test |
| 2026-12-25 | Seed env `LOHUWIKA_EMU_MATRIX_SEED` (shared with 079), default 80 | rd.md R5: "as in 079" |
| 2026-12-25 | Host computes every byte, digest (FNV-1a) and the random sequence itself (Rust model) | Firmware results are compared, never taken as pass |
| 2026-12-25 | Tests advance in 2 ms slices | ESP32 NVS flash work runs about 100x slower than real time on the host (ESP32-S3 about 7x); a 20 ms `advance` hit the 10 s wall-clock limit of `client::STEP` alone on an idle machine (2 of 3 runs of `nvs_full`) |
| 2026-12-25 | `validation_runtime::run` is `pub(crate)` | `memory_matrix.rs` reuses its `Run` client; no behaviour change |
| 2026-12-25 | `nvs_full` bound: 4 entries per 64 byte blob, one page free: count x 4 within (pages - 1) x 126 and 2 pages less | NVS layout (`[storage]`); measured 155 blobs, 621 of 756 entries |

## Rejected approaches

- `serve` restart for R3: loses NVS by design (see above).
- Extending `validate`: would replace an image other agents' tests use while they run.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, tree of `622f575`, after merging `origin/dev` with 009, 063, 068, 079, 084) | exit 101; summed 725 passed, 1 failed, 12 ignored. `esp32` `192 passed; 1 failed; 12 ignored`; the failure is `validation_runtime::speed_slow::nvs_rewrites_and_sector_erases_keep_working` "Timeout during advance" (known, emu#092). All 10 `memory_matrix` tests ok |
| `cargo test --release --locked -p lohuwika-emu --test esp32 validation_runtime::speed_slow::nvs_rewrites_and_sector_erases_keep_working` (alone, same tree) | `ok. 1 passed; 0 failed` (244.9 s) |
| each `memory_matrix` test alone, 3 runs (release) | all ok; medians in `docs/esp32-memory-matrix.md` (medium 8 to 39 s, slow 66 to 154 s) |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo deny check` | clean; `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | all ok |

eval.md: C1 `boundaries`, C2 `boundaries_detect_wrong_pattern`, C3 `heap_limit`,
C4 `heap_limit_detects_a_wrong_matrix`, C5 `nvs_survives_reset`, C6
`nvs_detects_lost_key`, C7/C8 `nvs_full`, C9 `nvs_random_sequence_repeats_with_its_seed`,
C10 `nvs_random_sequence_changes_with_the_seed`, C11 summary line
`memory: <chip>: <n> modules, psram <p> pass, <k> not present` and the
negative part of C2, C12/C13 time table in the doc.

## Test changes

None.

## Open points

- ESP32 NVS and flash work is about 15x slower on the host than on the
  ESP32-S3 (same virtual time). Likely the cause behind emu#092
  (`nvs_rewrites_and_sector_erases_keep_working` timeout); input for 092.
