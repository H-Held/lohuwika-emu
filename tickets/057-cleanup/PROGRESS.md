# 057 - Progress

Updated: 2026-12-14

## State

- Base: `dev` `bdc38f8`. Review done, findings F1 to F16 below.
- Scope left after R5: most code of the 19 tickets lies in locked or
  about-to-merge areas (018 `scripts/` `docs/` `CHANGELOG.md`; 025/028
  `qemu/`, `simavr/`, `renode/`, `bridge/src/{qemu,target,simavr,adapter,...}.rs`,
  `bridge/src/protocol/`, `bridge/src/radio/`, `cli/src/commands.rs`,
  `cli/tests/`; 020 `cli/tests/esp32*`; 055 `mem` command; 058
  `validation_pins.rs`). Editable: `bridge/src/upload/`, `bridge/src/module.rs`,
  `bridge/src/mem/{layout,mapfile,partition,runtime}.rs`,
  `bridge/src/qemu_reference.rs`, `bridge/tests/{input_only,sample}.rs`.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `bridge/src/upload/mod.rs` | duplication | block count of the compressed image computed twice (`Begin`, `Data` reply) | fixed: `data_blocks()` |
| F2 | `bridge/src/upload/port.rs` | other | `let mut stream = stream;` rebinding after `accept` | fixed: `Ok((mut stream, _))` |
| F3 | `bridge/src/upload/tests.rs` | duplication | fake chip computes the frame time itself, not `frame_ps` | kept: fake chip keeps an own formula, independent of the code under test |
| F4 | `bridge/src/upload/mod.rs` | dead code | `pub fn Host::level` used nowhere | kept: public item of the bridge crate (API rule) |
| F5 | `bridge/src/upload/port.rs` | bug | `discard_inputs_after` sends host bytes again at fixed 115200 baud, also after `CHANGE_BAUDRATE` | new ticket 060 |
| F6 | `bridge/src/upload/port.rs` | duplication | UART0 RX `UartEvent` built twice (`step`, `discard_inputs_after`) | kept: ticket 060 changes this code |
| F7 | `bridge/src/mem/layout.rs` | bug | `split_regions` loops forever (memory grows) for a map region outside every window that ends at a known region end; repro killed after > 60 s | new ticket 059 |
| F8 | `bridge/src/mem/runtime.rs` | bug | over-long UART line cut to 512 bytes is still parsed: wrong value (`main_stack_min=25` for 2500), repro | new ticket 061 |
| F9 | `bridge/src/mem/mod.rs`, `bridge/src/radio/medium.rs` | duplication | two `json_string` | kept: `mem/mod.rs` is 055 area (`mem` command), `radio/` 025 |
| F10 | `bridge/src/mem/mod.rs` | naming | `beside()` only wraps `with_extension`; comment promises "or a file in the ELF's folder" | kept: 055 area |
| F11 | `bridge/src/mem/mod.rs`, `cli/src/commands.rs` | duplication | PSRAM text built twice (`module_line`, `modules` table) | kept: 055 area, `commands.rs` changed by 028 |
| F12 | `bridge/src/mem/mapfile.rs` | other | output section open at `Cross Reference Table` or end of file (no blank line) is dropped | kept: GNU ld always writes the blank line; esp-idf-size behaviour not checked; candidate for next cleanup |
| F13 | `bridge/src/qemu.rs`, `bridge/src/renode.rs`, `bridge/src/simavr.rs` | duplication | `frame_bits` twice identical, `bits_per_frame` (041) a strict third | kept: files changed by 025/028 |
| F14 | `bridge/src/qemu_reference.rs`, `bridge/src/module.rs` | duplicate test | module table coverage checked in both (`module_variants_cover_every_size`, `built_in_table_parses_with_both_chips`) | kept: not exactly the same (045 checks against an own reference table) |
| F15 | `bridge/src/module.rs` | other | `Module::json` does not escape `name` | kept: names only from the built-in table, no quotes or control characters |
| F16 | `bridge/tests/input_only.rs` | duplication | fake endpoint builds `PinInfo` from `caps` by hand like `Endpoint` | kept: `endpoint.rs` 028 area; test helper is short |

## Next step

- Commit refactor, run TESTING.md commands, SUMMARY.md.

## Decisions and assumptions

- 2026-12-14: `bridge/src/mem/mod.rs` and `elf.rs` treated as 055 area: the
  ELF chip check of 055 goes into `static_report`.
- 2026-12-14: no review report in `docs/reviews/`, no CHANGELOG entry:
  `docs/` and `CHANGELOG.md` are 018 area and changed by 025/028 (R5). The
  report lives in `SUMMARY.md`. (assumed; 029 wrote both as new file / one
  section)

## Tests

| Command | Result (summary line) |
|---|---|

## Test changes

None.

## Open problems
