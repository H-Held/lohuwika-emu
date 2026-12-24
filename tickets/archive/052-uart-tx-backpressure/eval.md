# 052 - UART TX FIFO with back-pressure - Eval

## Setup

Linux, repository root (about 3 min for QEMU):

```sh
sh scripts/fetch-esp32.sh
sh scripts/build-qemu.sh
sh scripts/build-examples-esp32.sh
```

`T` = `cargo test --release --locked -p lohuwika-emu --test esp32`.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1 | positive | `T gap_printf_flood_blocks_like_a_real_uart` | 1 passed, 0 ignored: printf of 500 bytes takes at least 32000 us on `esp32` and `esp32s3` |
| C2 | R1 | positive | `T gap_printf_flood_of_3000_bytes_arrives` | 1 passed, 0 ignored: 2940 `F` arrive (3000 bytes less 60 newlines) |
| C3 | R1 | positive | `T gap_isr_output_interleaves_with_a_blocked_printf` | 1 passed, 0 ignored: main printf at least 40000 us, at least 30 `!` inside its block |
| C4 | R1 | positive | `T gap_boot_log_at_info_arrives_and_delays_app_main` | 1 passed, 0 ignored: full boot log, `app_main` not before (log bytes - 128) x 10 bit times |
| C5 | R1 | negative | in a temporary copy of the repository remove the UART FIFO patch of this ticket from `qemu/patches/`, rebuild QEMU, run C1 to C4 | all four fail |
| C6 | R1 | negative | `git diff origin/dev...HEAD -- cli/tests/esp32/validation_runtime.rs` | assertions of the four `gap_*` tests unchanged, only `#[ignore]` removed; every other changed expectation has a row in `docs/TEST_CHANGES.md` |

## Required tests

- `all` (ignored gap tests of other tickets stay ignored).

## Done when

- All checks and required tests pass.
