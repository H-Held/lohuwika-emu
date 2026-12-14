# 046 - Summary

- Result: done. Every GPIO of `esp32` and `esp32s3` offers `in` (ESP32
  GPIO34 to GPIO39 only `in`). An `edge` input reaches `GPIO_IN`/`GPIO_IN1`
  and the GPIO interrupts (rising, falling, any edge, low, high level).
  R1: `every_gpio_is_an_input` passes without `#[ignore]`;
  `gap_046_actual_input_pins` removed (TC-046-1).
- QEMU patch: `qemu/patches/0014-esp32-gpio-inputs.patch` (0010, 0013 left
  for 028, 025). Applies on dev and on dev + 025's 0010 + 0013 (checked
  with `patch --forward`); no file overlap with 0010/0013.
- Version impact: Y
- Last complete progress: this file (no PROGRESS.md was written).

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | Level kept in the GPIO model (`in_driven`, `in_level`); pad = own output if output enabled, else engine level, else IO_MUX pull-up | Keeps today's loopback and pull-up reads for pins the engine never drove. Engine levels survive a chip reset (the board keeps driving). |
| 2026-12-14 | Bridge sends `input <ps> <gpio> <level>` for every GPIO; ESP32-S3 handler of 0005 passes levels on; ESP32 machine gets its own input handler (GPIO only) | Core and protocol unchanged; one handler per machine. 048 (ESP32 EN/strapping) extends the ESP32 handler. |
| 2026-12-14 | Interrupt line = PRO or APP CPU bits set (one source `ETS_GPIO_INTR_SOURCE`) | QEMU's interrupt matrix has one line per source for both cores. |
| 2026-12-14 | `Chip::strapping` kept as reference data (`cfg_attr(not(test), allow(dead_code))`) | Only tests read it now; 048 needs it for the ESP32. |
| 2026-12-14 | New example `examples/<chip>/gpio_in`, shared component `examples/components/lohuwika_gpio_in` | `validate` is shared by other tickets; own small firmware keeps them apart. |

## Checks (no eval.md; own)

| # | Kind | Check | Result |
|---|---|---|---|
| C1 | positive | `every_gpio_is_an_input` (both chips, all pads) | pass |
| C2 | negative | `en_and_strapping_pins_are_inputs`: no `in` on esp32 `EN`, GPIO24, S3 GPIO22, GPIO49, `U0RXD`; ESP32 GPIO36 `out` false | pass |
| C3 | positive+negative | `esp32[s3]_inputs_reach_gpio_in_and_interrupts`: rising/falling/any/high-level/bank-1 lines with level and `GPIO_IN` mask, within 1 ms of the edge; wrong-direction edges and pin without interrupt give no line | pass both chips |
| C4 | negative | `esp32[s3]_level_before_the_setup_is_no_edge`: high before the setup, no interrupt at setup or falling edge; next rising edge one line | pass both chips |
| C5 | positive | `hello_lists_the_datasheet_pins_of_the_bare_chip`: every pin `in`, GPIO34-39 exactly `in` | pass |
| C6 | negative | tests detect a wrong model: old `pin_caps` -> C1, C2 fail; bridge without GPIO forwarding -> C3, C4 fail (4 of 4) | seen |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | all ok: 304 passed, 0 failed, 3 ignored (gap 047, 048, 049) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- speed_medium` | `FAILED. 78 passed; 1 failed; 9 ignored`; failed only `mem::speed_medium::mem_equals_idf_size` (local: no `esp_idf_size` module, known) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- gpio_in` | `ok. 4 passed` (about 10 s each: `speed_medium`) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --check` | clean |
| 020 check (temp merge of `origin/ticket/020-esp32s3-demo`, ignores and `gap_046_gpio4_has_no_input_mode` removed, demo rebuilt) | `demo` 3 passed, after a fix of 020's test helper (see open points) |

## Test changes

TC-046-1 (`docs/TEST_CHANGES.md`, commit trailer). Board row "Test changes"
on `dev`: still to add at merge.

## Open points

- 020: `demo_run` sends all GPIO4 edges before running in 5 ms steps; the
  second edge (t0 + 6 ms) lies past the first horizon -> `P0007 time ... is
  after the end of the granted horizon`. Fix in 020: send each edge once the
  run reached it (done so in the temp check; then all 3 pass).
- Merge conflicts expected (trivial): `qemu/README.md` (025 adds 0010-0013
  lines at the same place), `cli/tests/esp32.rs` and `CHANGELOG.md` with 020.
- Not modelled: NMI, SDIO and wake-up interrupt bits, pull-down, `FUN_IE`
  (level seen without input enable), inputs on pins routed to a peripheral
  output.
