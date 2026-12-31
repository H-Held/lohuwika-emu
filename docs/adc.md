# ADC of `esp32` and `esp32s3`

A conversion that software starts (emu#047: ESP-IDF `adc_oneshot_read`, ROM,
Arduino `analogRead`) and every conversion with DMA (emu#075: ESP-IDF
`adc_continuous`) asks the engine for the voltage of the pin (`sample`, `value`; LoHuWiKa `docs/protocol/DRAFT.md` 9.8, 9.9).

## Use

- Agree the capability `sample`, map the pin with mode `adc`.
- Not mapped, but converted by the firmware: `EMU012`, session ends. A warning
  before it names unit, channel and GPIO.

| Chip | ADC1 | ADC2 |
|---|---|---|
| `esp32` | GPIO36, 37, 38, 39, 32, 33, 34, 35 (channel 0 to 7) | GPIO4, 0, 2, 15, 13, 12, 14, 27, 25, 26 (channel 0 to 9) |
| `esp32s3` | GPIO1 to GPIO10 | GPIO11 to GPIO20 |

## Model

- Voltage taken at the start of the conversion. Result after 5 us (`esp32`,
  200 ksps) or 10 us (`esp32s3`, 100 ksps): datasheet rates.
- Below the range: code 0. Above: 4095. No noise, no spread between chips.
- `esp32`: code follows what ESP-IDF's calibration reports for a chip with
  Vref 1100 mV and no eFuse values. Calibrated reading = engine voltage within
  2 LSB; 12 dB above 2450 mV (non-linear on the chip): within 15 mV.
  Width 9 to 12 bit.
- `esp32s3`: full scale 950, 1250, 1750, 3100 mV for 0, 2.5, 6, 12 dB, slightly
  bent as on the chip. Calibrated reading = engine voltage within 2 LSB, plus
  the rounding of ESP-IDF (each term of its correction cut to whole mV): up to
  1 mV, at 12 dB 1.5 mV.
- `esp32s3` eFuses: calibration values (`BLK_VERSION_MAJOR` 1) only if at least
  one pin is mapped as `adc`. With them ESP-IDF skips its OCode calibration at
  power-on, so the boot is shorter than without an `adc` pin.
- DMA: one conversion per period of the digital controller, voltage at that
  time, results to memory when a frame is complete. `esp32` (I2S0): the two
  16 bit results of a word are swapped, as on the chip.
- `esp32` with the `esp_wifi` shim ([wifi.md](wifi.md)): ADC2 belongs to Wi-Fi
  from `esp_wifi_start()` to `esp_wifi_stop()`; `adc_oneshot_read` returns
  `ESP_ERR_TIMEOUT`.

## Limits

- No ULP conversions, no Hall sensor.
- DMA: no IIR filter, no threshold monitor, no arbiter. Conversions without DMA
  (random numbers of the bootloader) ask the engine nothing.
- Over-voltage (clamp current, damage) is not modelled here.
- DAC and touch: [dac-touch.md](dac-touch.md).
