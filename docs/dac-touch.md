# DAC and touch pins of `esp32` and `esp32s3` (emu#074)

Protocol: message `analog`, pin modes `dac` and `touch` (LoHuWiKa
`docs/protocol/DRAFT.md` 9.15 and 6).

| Chip | DAC | Touch |
|---|---|---|
| `esp32` | GPIO25 (DAC1), GPIO26 (DAC2) | T0 to T9: GPIO4, 0, 2, 15, 13, 12, 14, 27, 33, 32 |
| `esp32s3` | none | T1 to T14: GPIO1 to GPIO14 |

The modes and capabilities are in the `hello` of the endpoint only when the
engine offers the capability `dac` or `touch`. An older engine refuses mode
names it does not know.

## DAC

- Map the pin with mode `dac`. Every change of the output is an `analog`
  message at its time: `volts` = 3.3 V * code / 255 without load.
- Off (`dac_oneshot_del_channel`, a chip reset, `EN` low): `on` `false`.
- The same code again sends nothing. A pin without mode `dac` sends nothing;
  `EMU014` warns once.
- Not modelled: cosine generator and DMA output (ESP-IDF `dac_cosine`,
  `dac_continuous`). The firmware runs on, the pin gets no waveform:
  `EMU017` names register `0x3ff48898`.

## Touch

- Map the pin with mode `touch`. `edge` 1: touched, 0: released. Without an
  `edge`, or with another mode, the pad is untouched.
- The raw count of a pad has two values. They are chosen, not measured on a
  board: only the direction and a clear distance are like the chip.

| Chip | Untouched | Touched | Benchmark |
|---|---|---|---|
| `esp32` | 1000 | 400 (falls) | - |
| `esp32s3` | 30000 | 45000 (rises) | 30000, fixed |

- One scan started by software: count of the pad at the start, ready after
  the measuring time. `esp32`: all enabled channels at once, for the charge
  duration. `esp32s3`: the next enabled channel, count / 17.5 MHz.
- Scan timer (`touch_sensor_start_continuous_scanning`): after the first scan
  the counts follow the pads at once. After a stop the last counts stay.
- The mask of the channels past their threshold follows the counts.
- `esp32s3`: smooth data = raw data. The benchmark does not adapt: a pad that
  is touched from the start still has the benchmark 30000.
- Not modelled: touch interrupts (no callbacks of the ESP-IDF driver), wake-up
  by touch, denoise channel, proximity, waterproof, timeout, filter.

Tests: `bridge/tests/analog_touch.rs`, `bridge/tests/abi.rs`, and the cells
`dac` and `touch` of the matrix run ([esp32-matrix-run.md](esp32-matrix-run.md)).
