# 052 - Progress

Updated: 2026-12-19 17:45 UTC

## State

Done: core, QEMU patch `0019`, upload pause, tests, docs. R1: the four `gap_*`
tests pass. Merge waits for Henry's answer:
`decisions/open/2026-12-19-053-power-trace-golden.md` (on `dev`).

## Next step

After answer A: merge 053 first, then new times in
`cli/tests/traces/esp32s3_power.power` (own commit, `Test-Change: TC-052-4`),
full run, `SUMMARY.md`, merge.

## Decisions and assumptions

- 2026-12-19: the bytes stay in the bridge queue, the UART model only shows
  its fill level (at most 128). Without the bridge nothing changes.
- 2026-12-19: firmware that writes into a full FIFO: 1024 bytes are kept, then
  `EMU015` as before. The chip would lose bytes.
- 2026-12-19: `upload` pauses 50 ms after a failed SYNC (esptool
  `_connect_attempt`). The ROM listens to UART0 and UART1 in turn, 2 ms each;
  our attempts came every 104.0 ms = 26 cycles, so all met the same phase. It
  worked before only by the phase of the first attempt.

## Rejected

- A change of the UART model for the failed SYNC: the ROM code itself drops
  the first bytes of a frame that starts before the switch to UART0.

## Test changes

- TC-052-1 to TC-052-5: see `docs/TEST_CHANGES.md`. TC-052-4: golden times per
  Henry's answer A (2026-12-21), measured on 2026-12-25 after the merge of 053.
  TC-052-5: bug in the ADC test found after the merge of 075: a line cut at the
  run end was read as a value.

## Tests

- Without patch `0019` the eight tests of TC-052-1 and TC-052-2 fail.
- `sync_gets_through_at_every_phase_of_the_rom_listening_cycle` fails without
  the pause.

- Full run on 46050df, 2026-12-19: `cargo test --workspace --release --locked
  --no-fail-fast`: 580 passed, 1 failed, 4 ignored. The failure is
  `speed_medium::power_states_of_waiti_and_clock` (golden times). fmt, clippy,
  deny: ok. Linux only.

## Open problems

- `power_states_of_waiti_and_clock` fails until the decision: golden times.
