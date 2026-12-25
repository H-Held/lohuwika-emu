# 020 - Summary

- Result: partly done. Firmware complete (R1), built (R2), README (R5).
  Test (R4): GPIO2 timing, `tick` lines, "no edge, no `btn`" pass. The `btn`
  tests (C3, C7) are ignored: the target refuses GPIO4 mode `in` (gap
  emu#046). CI artifact (R3) needs a `.github/` change: open.
- Merged into: dev (by the main session)
- Version impact: Y
- Last complete progress: none (no `PROGRESS.md` on this branch; this file)

## Decisions

| When | What | Why |
|---|---|---|
| 2026-12-14 | Test in `cli/tests/esp32/demo.rs`, module of `esp32.rs` | Ticket says `cli/tests/esp32.rs`; S3 example tests moved to `cli/tests/esp32/` modules (bank1, route, ...). Same test binary `--test esp32`. |
| 2026-12-14 | 20 ms window starts 0.5 ms before the first GPIO2 edge `t0` | Firmware starts after the boot (first edge at 43.003628 ms), not at 0. |
| 2026-12-14 | Tick 0 with the first timer call, tick n with call 10 n + 1 | Window then holds exactly `tick 0`, `tick 1` (R4). |
| 2026-12-14 | `btn` tests as `#[ignore = "gap emu#046: ..."]` plus `gap_046_gpio4_has_no_input_mode` (today's behaviour) | Precedent of emu#045. New emulator features out of scope here. |
| 2026-12-14 | CMake project `esp32s3-demo`, script copies the ELF to `downloads/examples/esp32s3/esp32s3-demo.elf` | Artifact name of R3 and C1; image stays `demo.bin` like the other examples. |
| 2026-12-14 | `gap_046_...` (1.1 s) stays in `speed_medium` | Needs QEMU; fast tests run in jobs without QEMU (emu#058). Same as `serve_starts_and_stops_qemu`. |
| 2026-12-14 | README: paragraph, not table row | `examples/README.md` has no table. |

## Checks (eval.md)

| # | Result |
|---|---|
| C1 | pass: `downloads/examples/esp32s3/esp32s3-demo.elf` and `demo.bin`, script exit 0 (in docker image `lohuwika-esp-build`) |
| C2 | pass: 20 edges, gaps 999.962 to 1000.033 us (max deviation 0.0038 %), first rising; `tick 0\r\ntick 1\r\n`, 9.999936 ms apart |
| C3 | not run: ignored, gap emu#046 (`pinmap` GPIO4 `in`: `P0010 invalid value for 'pins[1].mode' in 'pinmap': mode 'in' not offered by pin 'GPIO4'`) |
| C4 | pass: no `btn` without input edge (exact text check in C2 test) |
| C5 | open: CI keeps no artifact (see open points) |
| C6, C10 | pass: ad-hoc link check, `examples/README.md` has no Markdown links |
| C7 | not run: ignored, gap emu#046 |
| C8 | pass: `git diff origin/dev -- examples/esp32s3/sdkconfig.defaults` empty |
| C9 | pass: temp copy without `examples/esp32s3/demo`: `error BUILD001: demo does not build, see downloads/examples/esp32s3/build-demo.log`, exit 1 |
| C11 | pass: copy with link `esp32s3/demo/missing.md`: `broken link: esp32s3/demo/missing.md`, exit 1 |

## Tests

| Command | Result |
|---|---|
| `cargo test --workspace --release --locked -- --skip speed_medium --skip speed_slow` | all ok: 304 passed, 0 failed, 4 ignored (28 binaries) |
| `cargo test --release --locked -p lohuwika-emu --test esp32 -- speed_medium` | `FAILED. 76 passed; 1 failed; 11 ignored`; only `mem::speed_medium::mem_equals_idf_size` (local only: no `esp_idf_size` module for host Python 3.14; CI runs it) |
| `... --test esp32 -- demo` | `ok. 2 passed; 0 failed; 2 ignored` |
| times, median of 3 | `demo_toggles_gpio2_and_sends_ticks` 28.25 s, `gap_046_gpio4_has_no_input_mode` 1.11 s |
| `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | clean |

## Test changes

None (new tests only).

## Not verified, open points

- R3 artifact: `.github/workflows/rust.yml` job `emulators` builds `demo`
  (script lists it) but uploads no artifact. Needs an
  `actions/upload-artifact` step for
  `downloads/examples/esp32s3/esp32s3-demo.elf`: protected file, Henry's
  decision. emu#018 package then takes the ELF from that path.
- C3, C7 (`btn`): wait for emu#046 (GPIO input model). emu#046 must also
  remove `#[ignore]` from `demo_btn_after_rising_edge_on_gpio4`,
  `demo_falling_edge_on_gpio4_is_no_btn` and the gap test in
  `cli/tests/esp32/demo.rs`. Firmware GPIO4 ISR code untested until then.

## Check with 046 (2026-12-14)

Temp merge of `ticket/046-esp32-gpio-inputs`, ignores removed: all 3 demo
tests pass (`demo_toggles_gpio2_and_sends_ticks`,
`demo_btn_after_rising_edge_on_gpio4`, `demo_falling_edge_on_gpio4_is_no_btn`).
Needed a helper fix (commits 43ff743, next one): the endpoint drops inputs
after an early stop (DRAFT.md section 7), so `run()` sends each GPIO4 edge
at `t_acc`. After 046 is on `dev`: merge `dev`, remove the two ignores and
`gap_046_gpio4_has_no_input_mode` (Test-Change), then merge.
