# 105 - EMU028 cache folder on Windows and macOS - Eval

## Setup

`cargo test --release --locked -p lohuwika-emu --test esp32 -- classic::missing_rom`;
GitHub Actions run of the ticket branch.

## Checks

| # | Req | Kind | Step | Pass when |
|---|---|---|---|---|
| C1 | R1, R2 | positive | CI jobs `Test` on Linux, Windows, macOS | `classic::missing_rom_is_emu028` ok on all three |
| C2 | R1 | negative | wrong cache folder in `paths::cache_dir` (temp copy, Linux) | `missing_rom_is_emu028` fails |

## Required tests

- `cargo test --release --locked -p lohuwika-emu --test esp32 -- classic::`

## Done when

- All checks and required tests pass.
