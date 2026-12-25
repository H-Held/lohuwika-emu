# 097 - Summary

- Result: done. Three fixes in the ESP32 I2C master model,
  `qemu/patches/0027-esp32-i2c-pins.patch` (changed in place). R1: after an
  address NACK with ack check off, the rest of the `WRITE` goes out as data
  bytes that no device takes and none acknowledges (flag `trans_nack`). R2:
  with ack check on unchanged (`ACK_ERR`, stop). R3: a command that adds no
  line change (after `END`) keeps SCL and SDA at their levels. R4: the ESP32
  stop hold uses 14 bits; other ESP32 fields 10 bits, ESP32-S3 9 bits. Test
  firmware `examples/esp32/i2c_wire`, tests `cli/tests/esp32/i2c_wire.rs`.
- Merged into: dev
- Version impact: Z (bug fix)
- Last complete progress: commit `35e5c8a`, `tickets/097-esp32-i2c-nack-without-ack-check/PROGRESS.md`

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-25 | 0027 changed in place, no new patch | It is the model of 088; one place |
| 2026-12-25 | After an address NACK without ack check the transfer stays open with `trans_nack`; later bytes are not sent to the bus and count as NACK (a later `WRITE` with ack check gets `ACK_ERR`) | No device is addressed on the chip either |
| 2026-12-25 | C6 measures the stop hold from the stop condition (SDA rises) to TRANS_COMPLETE, as the difference of two runs (2000, 1000 cycles) | ESP32 TRM: stop hold is the delay after the stop; SCL to SDA is the stop setup (eval.md mixed them up). The difference cancels the firmware poll loop |
| 2026-12-25 | C1 data bytes 0x90 0x01, not 0x90 0x91; the tmp105 pointer is read back by the read of phase 4 (temperature MSB 0x19, before the fix config 0x00) | 0x01 moves the pointer, which a read shows; fewer bytes on the wire |
| 2026-12-25 | Tests on the ESP32 only | The ESP32-S3 has no device on its bus (R1); R3 code is shared; its stop hold mask is unchanged |
| 2026-12-25 | New firmware and test file, not the matrix firmware | 090 changed `matrix.rs` and the matrix firmware at the same time |
| 2026-12-25 | Test client `no_drain()` | One stop per edge; the 100 ms drain check per stop made the run 72 s (as `classic_en.rs`, `sleep.rs`) |

## Rejected approaches

- A readback phase of the tmp105 configuration: more bytes on the wire.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --workspace --release --locked --no-fail-fast` (full run, commit `37e0515`, after merging `origin/dev` b1967d1) | exit 0; summed: 771 passed, 0 failed, 2 ignored (`esp32` `ok. 226 passed; 0 failed; 2 ignored`) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 matrix` (fixed QEMU) | `ok. 40 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu --test esp32 i2c_wire` (fixed QEMU, 3 runs) | `ok. 7 passed; 0 failed`, 4.3 s, 4.3 s, 7.1 s (medium) |
| same, QEMU of `dev` before the fix (C2, C5, C7) | `FAILED. 3 passed; 4 failed`: `read=0` not `read=19`; phase 3 without stop after END (`... Bit(1), Bit(1)`); `SCL and SDA change at the same time 27773584000 ps`; stop hold difference -300000 ps (-24 cycles) |
| `cargo fmt --check`, clippy `-D warnings`, `cargo deny check`, hygiene | clean; `advisories ok, bans ok, licenses ok, sources ok` |

C1: `a_write_after_an_address_nack_without_ack_check_reaches_no_device`.
C3: `an_address_nack_with_ack_check_stops_after_the_address` (passes before
and after: unchanged behaviour). C4/C5:
`a_command_without_line_change_after_end_keeps_the_levels`,
`an_end_alone_after_a_read_with_ack_keeps_both_lines_low`. C6/C7:
`the_esp32_stop_hold_has_14_bits` (also: stop setup 0x400 + 400 gives 400
cycles). Decoder: `the_decoder_finds_conditions_and_refuses_edges_at_the_same_time`.

## Test changes

None (new tests only).

## Open points

- The shared QEMU must be rebuilt with the new 0027.
- Edge case "read after the NACK in the same command list": not tested; the
  read gives 0xff as before (`i2c_recv` without a device).
- Matrix review items Q7 to Q15 of 096 stay (see the review).
