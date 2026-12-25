# 097 - Progress

Updated: 2026-12-25 11:15 UTC

## State

Fix in `qemu/patches/0027-esp32-i2c-pins.patch` done (R1, R3, R4). Test
firmware `examples/esp32/i2c_wire`, tests `cli/tests/esp32/i2c_wire.rs`.
First version (13 bytes on the wire): all tests pass with the fix, the
three bug tests fail on the QEMU of `dev`. The firmware now puts fewer bytes
on the wire (each edge costs about 0.1 s of wall time); re-run on both QEMUs
after the rebuild with 0029 (emu#090, merged from `dev`).

## Next step

Rebuild QEMU and firmware, run `i2c_wire` on the fixed and the `dev` QEMU,
time class, then full run and merge.

## Decisions and assumptions

- 2026-12-25: change 0027 in place (it is the code of 088, this ticket's
  model), no new patch. Reason: one place for the model.
- 2026-12-25: after an address NACK without ack check, the model keeps
  the transfer open with a flag `trans_nack`: later bytes are data that no
  device takes and are not acknowledged (also for a later `WRITE` with ack
  check on: `ACK_ERR`).
- 2026-12-25: C6 deviates from eval.md. The stop hold is the time from the
  stop condition (SDA rises) to the end (TRANS_COMPLETE), as in the ESP32
  TRM; SCL rise to SDA rise is the stop setup. The test measures the stop
  hold by a GPIO edge that the firmware sets on TRANS_COMPLETE, as the
  difference of two runs (2000 and 1000 cycles), so the poll loop cancels.
- 2026-12-25: C1 uses the data bytes 0x90 0x01 (not 0x90 0x91): 0x01 moves
  the tmp105 pointer, which a later read shows.
- 2026-12-25: tests on the ESP32 only. The changed code is shared with the
  ESP32-S3 except the stop hold mask (ESP32-S3 unchanged, 9 bits); the
  ESP32-S3 has no device on its bus for R1.

## Rejected approaches

- Read back the tmp105 config in its own phase: four more bytes on the wire
  (about 10 s more wall time); the read of phase 4 shows the pointer.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu --test esp32 i2c` (first firmware, fixed QEMU) | `ok. 9 passed; 0 failed` |
| `cargo test --release --locked -p lohuwika-emu --test esp32 i2c_wire` (first firmware, QEMU of `dev`) | `FAILED. 2 passed; 4 failed`: config=60, no stop after END, stop hold difference -300000 ps; decoder test had a wrong expectation (fixed before commit) |

## Test changes

None.

## Open problems

- Each reported edge costs about 0.1 s of wall time on the ESP32 target
  (one `advance` per edge), so I2C tests with many bytes are slow.
