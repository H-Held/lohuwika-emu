# Matrix run of `esp32` and `esp32s3` (emu#079)

Every function of the chip matrix ([chip-matrix.md](chip-matrix.md)) runs on
every pin it lists. Firmware `examples/<chip>/matrix` configures one pin per
command. The test `cli/tests/esp32/matrix.rs` drives and measures the pins
over the endpoint protocol. Green means: the emulator does it on that pin.

```sh
sh scripts/fetch-esp32.sh && sh scripts/build-examples-esp32.sh
cargo test --release --locked -p lohuwika-emu --test esp32 matrix -- --nocapture
```

Output per chip: `matrix: <chip>: <n> cells, <m> pass, <i> ignored, <k> not run`.
`n` is the number of cells of the matrix file; `n = m + i + k` when every run
cell passes.

## Commands

UART0, 115200 baud 8N1, one line per command, one answer line.

| Command | Action | Answer |
|---|---|---|
| `<pin> reset` | plain GPIO, no driver, no pull | `ok` |
| `<pin> input` | input, no pull | `ok <level>` |
| `<pin> pull-up`, `<pin> pull-down` | input with that pull resistor | `ok <level>` |
| `<pin> output <0\|1>` | push-pull output | `ok` |
| `<pin> open-drain <0\|1>` | open-drain output, input on | `ok <level read>` |
| `<pin> push-pull <0\|1>` | push-pull output, input on (emu#087) | `ok <level read>` |
| `<pin> pwm <hz> <percent>` | LEDC low speed channel 0, timer 0, 10 bit | `ok` |
| `<pin> uart-tx <hex>` | UART1 TX on the pin, sends the bytes (1 to 16) | `ok` after the last byte |
| `<pin> uart-rx <count>` | UART1 RX on the pin | `ok`, then `rx <hex>` of what came within 50 ms |
| `<pin> i2c` | I2C0 master, SCL on the pin, SDA on the partner pin, probe of address 0x3c | `ok <esp_err_t>` |
| `<pin> spi-out` | SPI2 master 1 MHz mode 0, SCLK on the pin, MOSI on the partner, byte 0xa5 | `ok` |
| `<pin> spi-in` | same, MISO on the pin, SCLK on the partner | `ok <byte read>` |
| `<pin> adc` | one-shot, 12 bit: attenuation 0 to 3 twice each, then 0 dB once | `ok <9 raw codes>` |
| `<pin> dac <code\|off>` | static DAC output 0 to 255, or off | `ok` |
| `<pin> dac tone` | cosine generator, 1 kHz for 1 ms (not modelled: `EMU017`) | `ok` |
| `<pin> touch` | touch channel of the pin: one scan, then the scan timer for 5 ms | `ok <one scan> <timer> <benchmark, ESP32 0> <1: past the threshold>` |

Errors: `err no-pin` (pad the chip lacks; ESP32 GPIO20 too), `err not-allowed`
(function the pad cannot have: an output function on ESP32 GPIO34 to GPIO39,
`adc`, `dac` and `touch` outside their channels), `err bad-command`, `err bad-arg`,
`err failed <esp_err_t>`, `err timeout <esp_err_t>` (SPI transfer not done
in 20 ms). The firmware judges nothing; only read values of inputs come from
it.

Pins of the firmware (`lohuwika_matrix.c`):

| Chip | Console | Select | Moved console | Partners |
|---|---|---|---|---|
| `esp32` | GPIO1, GPIO3 | GPIO33 | GPIO22, GPIO23 | GPIO26 (GPIO27 for 26) |
| `esp32s3` | GPIO43, GPIO44 | GPIO21 | GPIO47, GPIO48 | GPIO38 (GPIO39 for 38) |

The firmware reads the select pin with its pull-down at start. High: UART0
moves to the moved console pins, so the console pins can be tested. Ready
line: `matrix ready <chip> default` or `matrix ready <chip> moved`. On a
real board tie the select pin low.

## Checks per function

A pin has one mode per session, so each chip runs an `out`, an `in`, an
`adc`, a `dac` (`esp32`) and a `touch` session, and for the console pins an `out` and an `in` session with
UART0 moved. After each cell: `reset`. Time limit: 2 s wall time per cell;
a failure names chip, pin and function.

| Function | Session | Pass when |
|---|---|---|
| `output` | out | levels 0, 1, 0: level after the answer as written; each change is an edge between the command's end and the answer |
| `open-drain` | out, in | out: as `output`. in: written 1 with the host at 0 reads 0, at 1 reads 1 (released line) |
| `input` | in | host drives 1, then 0: read back the same |
| `pull-up` | in | pin open (not driven in the session): reads 1; host drives 0: reads 0 |
| `pull-down` | in | pin open after the pull-up: reads 0; host drives 1: reads 1 |
| `pwm` | out | `pwm` message on the pin: 1 kHz 25 %, then 4 kHz 60 %, period and high time within 1 % of the period |
| `uart-tx` | out | `uart` message on the pin with the 3 bytes, 115200 baud within 1 % |
| `uart-rx` | in | the host's 3 bytes on the pin come back in `rx` |
| `i2c` | out | at least 18 edges on SCL (9 clocks) |
| `spi-out` | out | at least 16 edges on SCLK (8 clocks) |
| `spi-in` | in | host drives 1: `ff`; 0: `00` |
| `adc` | adc | per attenuation: voltages at 1/4 and 3/4 of the matrix range give rising codes inside (0, 4095); 3 V at 0 dB gives 4095 |
| `dac` | dac | `analog` between the command's end and the answer: code 128 gives 3.3 V * 128 / 255, 255 gives 3.3 V, `off` gives `on` `false` |
| `touch` | touch | no value yet: untouched counts; host gives 1: touched counts, past the threshold; 0: untouched again ([dac-touch.md](dac-touch.md)) |
| `input-only` | out | `output 1` and `pwm` give `err not-allowed` |

Edge cases in the `out` session: `adc` on an output pad without ADC gives
`err not-allowed` and leaves level 1; missing pads (`esp32` 20, 24, 28, 40;
`esp32s3` 22, 25, 49) give `err no-pin`.

Not run: `strapping` (emu#048, latched at reset),
and the memory bus attributes `spi-mem`, `psram`, `octal-psram` (facts about
the pad, nothing firmware runs; the pad's other functions run).

Random sequence (R4): `*_random_sequence_passes` run 60 cells in an order
from a seed. Default 79; `LOHUWIKA_EMU_MATRIX_SEED=<n>` overrides it. The
order is printed: `matrix: <chip>: seed <n>: <pin> <function>, ...`.

## Gaps (2026-12-25)

Each gap: `#[ignore = "gap emu#NNN: ..."]` test `<chip>_gap_NNN` (runs the
cells, fails until fixed) and a test of today's behaviour in `speed_medium`.

No gap is open (2026-12-25). A new one adds a row here:

| Ticket | Cells | Today |
|---|---|---|

Closed: emu#086 (`pull-up`, 2026-12-25). Its cells run in the every-cell
tests; `<chip>_gap_086` still runs them alone (`fixed` in `matrix.rs`).
Since then `pull-down` is sharp too: the pad open after the pull-up reads 0
only when the pull-up is off again.

Closed: emu#087 (`open-drain`, 2026-12-25). Its cells run in the every-cell
tests; `<chip>_gap_087` still runs them alone (`fixed` in `matrix.rs`).
`push-pull` is no matrix function: `drive` in `matrix.rs` checks with it
that a push-pull output keeps its own level while the host drives the other.

Closed: emu#088 (`i2c`, 2026-12-25). Its cells run in the every-cell tests;
`<chip>_gap_088` still runs them alone (`fixed` in `matrix.rs`). The tests
`i2c::<chip>_address_probe_on_the_pins` decode the probe from the SCL and
SDA edges: start, address 0x3c with the write bit, NACK, stop, 100 kHz
within 1 %, answer `ok 261` (`ESP_ERR_NOT_FOUND`).

Closed: emu#089 (`spi-out`, `spi-in`, 2026-12-25). Its cells run in the
every-cell tests; `<chip>_gap_089` still runs them alone (`fixed` in
`matrix.rs`). `spi::<chip>_byte_on_the_pins` also checks the SPI wire: 8
clocks, the bits of 0xa5 on MOSI at the rising edges, 1 MHz within 1 %.

Closed: emu#090 (ESP32 UART pins through the GPIO matrix, 2026-12-25).
Its cells (`uart-tx` except GPIO10, `uart-rx` except GPIO9, every cell of
GPIO1 and GPIO3) run in the every-cell tests; `esp32_gap_090` still runs
them alone (`fixed` in `matrix.rs`).

Closed: emu#074 (`dac`, `touch`, 2026-12-31). They were "not run" until then;
`dac_touch` in `matrix.rs` checks what the cells do not: only changes are
sent, `EN` switches the DAC off, the ESP32-S3 has none, other pads stay
untouched.
