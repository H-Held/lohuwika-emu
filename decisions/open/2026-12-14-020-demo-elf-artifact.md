# 020: may the `emulators` job keep `esp32s3-demo.elf` as artifact?

- Ticket: 020
- Asked: 2026-12-14, DennisPockrandt
- Status: open

## Question

020 R3: CI job `emulators` builds the demo and keeps `esp32s3-demo.elf`
as artifact. The build already happens (the build script lists `demo`).
`.github/workflows/rust.yml` has no `upload-artifact` step. May I add one
step to the `emulators` job, after the ESP32 build:

```yaml
      - name: Keep ESP32-S3 demo firmware
        if: runner.os == 'Linux'
        uses: actions/upload-artifact@v4
        with:
          name: esp32s3-demo-elf
          path: downloads/examples/esp32s3/esp32s3-demo.elf
          retention-days: 30
```

## Why it matters

emu#018 package and studio#011 take the ELF from CI. Without the step,
018 must build the demo itself.

## Options

| Option | Consequences |
|---|---|
| A: add the step above | ELF downloadable per run; 30 days storage |
| B: no artifact, 018 package job builds the demo | No `rust.yml` change; 018 job longer |

## Recommendation

A.

## Blocked

R3 of 020. 020 also waits for emu#046 (GPIO4 input, R4 `btn` part).

## Can continue

Everything else.
