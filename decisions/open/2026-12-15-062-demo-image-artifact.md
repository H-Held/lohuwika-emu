# 062: CI artifact with the flash image `demo.bin`?

- Ticket: 062
- Asked: 2026-12-15, DennisPockrandt
- Status: open

## Question

The job `emulators` keeps only `esp32s3-demo.elf`. `serve --target esp32s3`
needs the flash image `demo.bin` and refuses the ELF (EMU018). May the job
keep both files? `.github/` is protected.

## Options

| Option | Consequences |
|---|---|
| A: artifact path lists `esp32s3-demo.elf` and `demo.bin` | Users can start the demo without building it. One more line |
| B: no change | The artifact cannot be started |

## Recommendation

A.

## Blocked

Nothing. 062 (error text, package) goes on.

## Can continue

Everything.

## Answer

Only Henry's explicit answer, with date. Filled in by Henry's AI.
