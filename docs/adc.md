# ADC of `esp32` and `esp32s3`

emu#047: a conversion that software starts (ESP-IDF `adc_oneshot_read`, ROM,
Arduino `analogRead`) asks the engine for the voltage of the pin
(`sample`, `value`; LoHuWiKa `docs/protocol/DRAFT.md` 9.8, 9.9).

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
- `esp32s3`: linear, full scale 950, 1250, 1750, 3100 mV for 0, 2.5, 6, 12 dB.

## Limits

- No DMA conversions (`adc_continuous`), no ULP conversions, no Hall sensor.
- `esp32s3`: no calibration values in the eFuse.
  `adc_cali_create_scheme_curve_fitting` returns `ESP_ERR_NOT_SUPPORTED`, as on
  a chip without them.
- `esp32`: ADC2 also converts while Wi-Fi runs; on the chip
  `adc_oneshot_read` returns `ESP_ERR_TIMEOUT`.
- Over-voltage (clamp current, damage) is not modelled here.
- DAC and touch: not modelled (emu#074).
