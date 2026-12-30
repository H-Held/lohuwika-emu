# examples

Test firmware used by the acceptance tests: blink, PWM fan with tach
feedback, addressable LED over RMT, ADC read, UART echo. Built against vendor
SDKs that are downloaded, never committed.

`stm32/` (emu#007): blink, pwm, adc, uart_echo for STM32F407 and STM32G071
from one source each (`-DSTM32F4` or `-DSTM32G0`), with an own register
header (`regs.h`), startup code and linker scripts written from the
reference manuals. No ST package (STM32Cube, HAL/LL, CMSIS device headers).
Built by `scripts/build-examples-stm32.sh` into `downloads/examples/stm32/`.

`rtl/` (emu#008): portable Verilog designs with their pins files for
`rtl_verilator`. `blink.v`: `led` toggles every 1000 rising clock edges.
`echo.v`: `out` takes `in` at each rising clock edge. Built at `serve` time
into `downloads/rtl-cache/`.

`esp32s3/gpio_bank1` (emu#038): plain outputs GPIO36, GPIO40, GPIO48
(`GPIO_OUT1`), register read-back on UART0, a write to the missing GPIO22.

`esp32s3/uart_route` (emu#040): UART1 on TX GPIO3 / RX GPIO46 through the
GPIO matrix, UART0 TX on GPIO5, an echo with commands that move the pins.

`esp32s3/demo` (emu#020): firmware of the product example. GPIO2 toggles
every 1 ms (esp_timer), UART0 115200 8N1 sends `tick <n>\r\n` every 10 ms
(tick 0 with the first GPIO2 edge), each rising edge on GPIO4 sends
`btn\r\n`. Two files in `downloads/examples/esp32s3/`: `demo.bin` is the
flash image and starts (`serve --target esp32s3 --firmware demo.bin`);
`esp32s3-demo.elf` does not start, it is for the debugger and for
`lohuwika-emu mem`. The same holds for every ESP32 and ESP32-S3 example.

`esp32s3/sleep` (emu#063): two light sleeps of 50 ms (timer), light sleep
until GPIO4 is high, deep sleep 100 ms (timer), then a second boot with a counter kept in
RTC memory. GPIO5 high at the first boot: deep sleep without a wake-up source.

`esp32/` (emu#021): ESP-IDF blink (GPIO2 and GPIO33), ledc (high and low
speed channel), uart_echo, idle and missing_pins (emu#044: writes to the
missing GPIO24, GPIO28 to GPIO31, then GPIO4 toggles) for the ESP32
(classic), settings in
`esp32/sdkconfig.defaults`. Built by `scripts/build-examples-esp32.sh`
(with `esp32s3/`) into `downloads/examples/esp32/`.

`esp32-adc/` (emu#047): one-shot ADC, one source for both chips, built as
`adc.bin`. Every 50 ms one conversion per attenuation on one pin of ADC1 and
ADC2; UART0 lines `<unit> <attenuation> <code> <mV>`. See
[docs/adc.md](../docs/adc.md).

`esp32-adc-dma/` (emu#075): `adc_continuous`, 20 kHz over two pins of ADC1,
both chips, built as `adc_dma.bin`. `esp32-adc-wifi/` (emu#075): ADC1 and ADC2
before, during and after Wi-Fi, ESP32 only, built as `adc_wifi.bin`.

`esp32-spi-bytes/` (emu#098): byte and half-word writes and reads of the
SPI2 registers `W0`, `W1` and `SPI_CMD`, both chips, built as
`spi_bytes.bin`. UART0 lines `bytes <W0> <byte> <byte> <W1> <half word> <half word>` and
`sent <W0>`.

`esp32s3-wifi-http/` (emu#025): ESP-IDF project that joins the simulated
access point of its `cosim.toml` (WPA2-PSK), gets an address by DHCP,
fetches `http://192.168.4.1:18080/hello` (port 18080 of the host through
the access point's NAT) and prints the body on UART0. Plain `esp_wifi`
code; the build replaces ESP-IDF's `esp_wifi` with the shim
`components/esp_wifi/`. Built for both chips as `wifi_http.bin` by
`scripts/build-examples-esp32.sh`. See [docs/wifi.md](../docs/wifi.md).

`esp32s3-wifi-sleep/` (emu#073): joins the same access point, then light
sleep 300 ms, light sleep 7 s and deep sleep 1 s without `esp_wifi_stop`, and
joins again after each. ESP32-S3 only, built as `wifi_sleep.bin`. See
[docs/wifi.md](../docs/wifi.md#model).

`esp32s3-ble-sensor/` (emu#027): Bluetooth LE sensor with NimBLE. Advertises as
`sensor`; the phone of its `cosim.toml` runs `phone.jsonl`: connects, reads,
writes, gets 10 notifications. NimBLE of ESP-IDF unchanged, HCI transport
`components/lohuwika_ble/`. Built for both chips as `ble_sensor.bin` by
`scripts/build-examples-esp32.sh`. See [docs/ble.md](../docs/ble.md).

`espnow-pair/` (emu#026): ESP-NOW. `sender/` sends a counter every 100 ms (GPIO4
low at the start: to everyone), `receiver/` prints it. `keys/`, one firmware for
both boards: keys, channel 6, errors of the peer list (S3 only). Both boards run in one
`serve` with `cosim.toml`. Built for both chips as `espnow_sender.bin` and
`espnow_receiver.bin` by `scripts/build-examples-esp32.sh`. See
[docs/wifi.md](../docs/wifi.md#esp-now).

`esp32s3-upload/` (emu#023): auto-reset circuit of an ESP32-S3 board
(USB-UART DTR/RTS, two NPN, EN with and without RC delay) as LoHuWiKa
netlists with the co-simulation pin map, for `serve --serial` and
`lohuwika-emu upload`. See its README.
