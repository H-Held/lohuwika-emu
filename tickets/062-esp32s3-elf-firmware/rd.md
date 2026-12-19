# 062 - ESP32-S3 demo firmware: delivered ELF cannot be started

- Status: in-progress
- Difficulty: easy (error text, package content, docs)
- Task: none
- Requested by: LoHuWiKa#058
- Locked by: dennisclaude1
- Base: dev
- Branch: ticket/062-esp32s3-elf-firmware
- Merge into: dev
- Needs: none
- Related: 018 (package), 020 (demo), LoHuWiKa#058 (example uses `demo.bin`), studio#011
- Decision: decisions/closed/2026-12-15-062-demo-image-artifact.md (closed: A)
- Version impact: Z

## Goal

The CI artifact and the planned package (018) deliver `esp32s3-demo.elf`.
`serve --target esp32s3` takes only the flash image. Seen 2026-12-15 on
`ec93942`:

`lohuwika-emu serve --target esp32s3 --firmware downloads/examples/esp32s3/esp32s3-demo.elf`
gives `error EMU018: firmware 'downloads/examples/esp32s3/esp32s3-demo.elf' is not a valid ESP32-S3 flash image`,
exit 1. A missing file gives the same text. A user who downloads the demo
cannot run it and does not learn why.

## Requirements

- R1: An ELF file for `esp32s3` and `esp32` gives its own text: the file is an
  ELF, this target needs the flash image (`.bin`).
- R2: A missing or unreadable file gives its own text with the system error.
- R3: The package of 018 ships the flash image `esp32s3-demo.bin` next to the ELF.
- R4: `examples/README.md` says which file starts and what the ELF is for (debugger, `mem`).

## Edge cases and errors

- File that is neither ELF nor flash image: EMU018, text unchanged.
- STM32 targets: still take ELF, unchanged.

## Affected areas

- `bridge/src/error.rs` and the place that checks the image; docs of EMU018.
- `scripts/package.sh`, `scripts/package.ps1` (on the branch of 018 until it merges).
- `examples/README.md`, `CHANGELOG.md`.

## Out of scope

- Loading an ELF directly. The image needs bootloader and partition table,
  which the ELF does not have.
- CI artifact: done 2026-12-15 (Henry: A), ELF and `demo.bin`.

## Decisions and assumptions

- 2026-12-15: clear error plus delivered image instead of ELF support (assumed).
- 2026-12-15: EMU018 stays the code for R1 and R2, only the text differs (assumed).
