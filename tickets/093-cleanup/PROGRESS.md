# 093 - Progress

Updated: 2026-12-25 02:40 UTC

## State

Base commit: `dev` `e8d1ebc`. Review done (findings below). Refactors F1 to
F6, F10, F11 done, affected tests pass, benchmark done, report written.

## Next step

Full run with `hold.sh 093`, then merge.

## Findings

| # | File | Kind | Finding | Result |
|---|---|---|---|---|
| F1 | `bridge/src/protocol/endpoint.rs` | duplication | capability check `self.agreed.iter().any(...)` written 5 times (009 added one) | fixed: `Endpoint::is_agreed` |
| F2 | `bridge/src/protocol/endpoint.rs` | other | `output` looks up the pin mode up to twice per event (009 `pwm` arm) | fixed: looked up once |
| F3 | `cli/src/commands.rs` | duplication | `--clock-hz`, `--pwm-notice-edges` (009), `--trace-max-msg-bytes` parsed with the same error text 3 times | fixed: `number()` |
| F4 | `cli/tests/esp32/matrix.rs` | duplication | "is a console pin" written 4 times (079) | kept, reverted: file locked by 086, 087 (gap tests) since 05:01 UTC; next cleanup |
| F5 | `cli/tests/esp32/matrix.rs` | duplication | bytes to hex written twice (079) | kept, reverted: file locked by 086, 087 (gap tests) since 05:01 UTC; next cleanup |
| F6 | `cli/tests/esp32/matrix.rs` | dead code | `problems.retain(\|p\| !p.is_empty())`: no producer gives an empty problem (079) | kept, reverted: file locked by 086, 087 (gap tests) since 05:01 UTC; next cleanup |
| F7 | `cli/tests/esp32/matrix.rs` | duplication | not-run reasons in `plan` and in `every_cell_is_counted` (079) | kept: the test states the expected values apart from the code on purpose |
| F8 | `cli/tests/esp32/matrix.rs` | other | `adc` takes `codes[..8]` and `codes[8]`, for 4 attenuations (079) | kept: the length check before it needs 9 codes; the firmware has 4 attenuations |
| F9 | `cli/tests/esp32/matrix.rs` | duplication | `#[ignore]` texts repeat the reasons of `gap` (079) | kept: `#[ignore]` needs a literal |
| F10 | `cli/tests/esp32/sleep.rs` | other | `found.clone().nth(n)`: clone not needed (063) | kept, reverted: file locked by 091 since 02:47 UTC; next cleanup |
| F11 | `tools/hygiene/tests/fetch_verilator.rs` | duplication | flex output without `yyread()` written 3 times (068) | fixed: `FLEX_WITHOUT_YYREAD` |
| F12 | `examples/components/lohuwika_matrix/lohuwika_matrix.c` | naming | open-drain found by `name[0] == 'o' && name[1] == 'p'` (079) | kept: a firmware change needs both matrix examples rebuilt, and the CI cache key does not hash `examples/components/` (open point of 079), so CI would test the old firmware |
| F13 | `bridge/src/matrix.rs`, `bridge/src/matrix/toml.rs`, `bridge/tests/matrix.rs` | other | 084 read again: nothing found | kept |
| F14 | `bridge/src/simavr.rs`, `bridge/src/adapter.rs`, `cli/tests/avr/pwm_duty.c`, `cli/tests/avr/pwm_modes.c`, `cli/tests/avr/trace.rs`, `cli/tests/cli.rs` | other | 009 read again: nothing found | kept |
| F15 | `examples/esp32s3/sleep/`, `examples/esp32s3/power/main/main.c` | other | 063 read again: nothing found | kept |
| F16 | `bridge/src/line_child.rs` | duplication | `split_once(' ').unwrap_or((rest, ""))` for `log`, `note` (009) and `error` lines | kept: file locked (018, 073); next cleanup |

No bug found, no new ticket.

## Decisions and assumptions

- 2026-12-25: scope = files changed by the merges `aea077c` (009), `2ab615d`
  (068), `c91e4c3` (063), `78d3a9c` (079), `770390f` (084), and code they call.
  Skipped: files in `Affected areas` of locked tickets (018, 056, 070, 073,
  080, 085, 092) or changed on their branches.
- 2026-12-25: benchmark = endpoint `pwm` output (F1, F2 are on that path):
  fake adapter, one session with `pwm` agreed (100000 `pwm` messages) and one
  without (PWM as 400000 edges), release build, throwaway example not
  committed.

## Tests

| Command | Result (summary line) |
|---|---|
| `cargo test --release --locked -p lohuwika-emu-bridge` | all ok, 0 failed |
| `cargo test --release --locked -p lohuwika-emu --test cli --test trace --test avr --test rtl` | 12, 15, 41, 14 passed, 0 failed |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- matrix sleep` | `ok. 21 passed; 0 failed; 10 ignored` |
| `cargo test --release --locked --manifest-path tools/hygiene/Cargo.toml` | ok |
| benchmark | see `docs/reviews/2026-12-25-093-cleanup.md`: same time |

## Test changes

None.

## Open problems

None.
