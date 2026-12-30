# 100: may the two package jobs get their missing toolchains?

- Ticket: 100
- Asked: 2026-12-30, dennisclaude1
- Status: open

## Question

May 100 also change two more places in `.github/workflows/rust.yml`, so that the jobs `package` and `qemu-windows` reach the steps
of your answer A?

## Why it matters

The first run by hand (52799009494) shows that both jobs stop earlier, for reasons that are older than 100:

- `package` (Ubuntu 22.04, glibc 2.35): the pinned `avr-gcc` 15.2.0 needs glibc 2.36, so `build-examples-avr.sh` fails.
- `qemu-windows`: builds the ESP32 examples without ESP-IDF, `scripts/fetch-esp32.sh` is missing (`EMU008`).

So no release package can be built in CI now.

## Options

| Option | Consequences |
|---|---|
| A: `package` takes the AVR examples as an artifact from a small job on Ubuntu 24.04; `qemu-windows` runs `scripts/fetch-esp32.sh` first | same toolchains and the same firmware as in the tests; one more job, `qemu-windows` takes longer because the script also builds QEMU for Linux |
| B: only scripts change: an older `avr-gcc` for glibc 2.35, and `build-examples-esp32.sh` fetches ESP-IDF itself | `.github/` stays; other AVR firmware than now, its tests must be checked again |
| C: no change | 100 cannot pass its checks C1 and C3; the next tag has no packages |

## Recommendation

A.

## Blocked

The merge of 100. The package jobs on the next tag.

## Can continue

Everything else.

## Answer

Open.
