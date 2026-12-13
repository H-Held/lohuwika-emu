# 045 - Progress

- 2026-12-13: branch from `dev` (9bc1e8e). Lock set on `dev` 9bb86b7 (045, 050) after Git setup.
- 2026-12-13: toolchain in Docker (Ubuntu 24.04, rustup stable): scripts/fetch-esp32.sh, build-examples-esp32.sh.
- 2026-12-13: part A: `qemu_reference.rs` 17 passed, 4 ignored (gaps 046 to 049 confirmed failing with `--ignored`).
- 2026-12-13: part A QEMU: `cargo test --release --locked -p mspice-emu --test esp32 validation_pins`: `test result: ok. 4 passed; 0 failed; 0 ignored` (15.98 s, all 20 modules start). fmt and clippy `-D warnings` clean.
- 2026-12-13: part C in MSpice#135 (`crates/mspice-cli/tests/esp32_power.rs`): 16 passed.
- 2026-12-13: part B (firmware `validate`, both chips): agent run 15 passed, 10 ignored (gaps). Gaps -> tickets 050 to 056 (+ 025 Wi-Fi).
- 2026-12-13: check run: `cargo test --release --locked -p mspice-emu --test esp32 validation -- --skip speed_slow`: `test result: ok. 18 passed; 0 failed; 9 ignored`; bridge lib: `84 passed; 0 failed; 4 ignored`; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo fmt --check` clean. Not run here: speed_slow (NVS 181-200 s, wear gap), Windows build.
- 2026-12-13: speed_slow: `nvs_rewrites_and_sector_erases_keep_working` ok (137.26 s); wear gap test (100k erases, about 17 h at 0.6 s per cycle) not run.
- 2026-12-13: emu#050 limit per test (`--flash-endurance`, EMU045/EMU046). Full run (Docker Linux): bridge all ok; `--test cli --test serve --test esp32`: esp32 `97 passed; 0 failed; 9 ignored` (493.64 s), cli and serve ok. clippy, fmt clean.
