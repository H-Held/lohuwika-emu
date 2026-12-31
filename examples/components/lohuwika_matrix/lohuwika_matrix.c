// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// lohuwika_matrix: see include/lohuwika_matrix.h. One command at a time;
// the pin keeps its configuration until the next command for it (`reset`
// gives it back). The firmware judges nothing: it configures, acts and
// reports what it read; the host measures the pins.

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "driver/gpio.h"
#include "driver/i2c_master.h"
#include "driver/ledc.h"
#include "driver/spi_master.h"
#include "driver/uart.h"
#include "driver/touch_sens.h"
#include "esp_adc/adc_oneshot.h"
#include "esp_rom_gpio.h"
#include "esp_rom_sys.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "hal/touch_sensor_ll.h"
#include "hal/touch_sensor_periph.h"
#include "lohuwika_matrix.h"
#include "sdkconfig.h"
#include "soc/gpio_sig_map.h"
#include "soc/soc_caps.h"
#if SOC_DAC_SUPPORTED
#include "driver/dac_cosine.h"
#include "driver/dac_oneshot.h"
#endif

// Pads of the chip matrix (bridge/data/matrix/<chip>.toml). ESP-IDF's mask
// of the ESP32 still has GPIO20, a pad of the ESP32-PICO-V3 only (emu#078).
#if CONFIG_IDF_TARGET_ESP32
#define CHIP "esp32"
#define PADS (SOC_GPIO_VALID_GPIO_MASK & ~BIT64(20))
#define OUTPUT_PADS (SOC_GPIO_VALID_OUTPUT_GPIO_MASK & ~BIT64(20))
// Pulled high by the host before the boot: UART0 moves to ALT_TX, ALT_RX.
#define SELECT 33
#define ALT_TX 22
#define ALT_RX 23
// Second pin of I2C (SDA) and SPI (MOSI or SCLK); PARTNER_B when the pin
// under test is PARTNER_A.
#define PARTNER_A 26
#define PARTNER_B 27
#else
#define CHIP "esp32s3"
#define PADS SOC_GPIO_VALID_GPIO_MASK
#define OUTPUT_PADS SOC_GPIO_VALID_OUTPUT_GPIO_MASK
#define SELECT 21
#define ALT_TX 47
#define ALT_RX 48
#define PARTNER_A 38
#define PARTNER_B 39
#endif

#define CONSOLE UART_NUM_0
// UART of the uart-tx and uart-rx cells, routed to the pin under test.
#define CELL_UART UART_NUM_1
#define BAUD 115200
#define LINE 96

static adc_oneshot_unit_handle_t adc_units[SOC_ADC_PERIPH_NUM];

static void say(const char *text)
{
	uart_write_bytes(CONSOLE, text, strlen(text));
	uart_write_bytes(CONSOLE, "\n", 1);
	uart_wait_tx_done(CONSOLE, portMAX_DELAY);
}

static int partner(int pin)
{
	return pin == PARTNER_A ? PARTNER_B : PARTNER_A;
}

static int hex_value(char c)
{
	if (c >= '0' && c <= '9')
		return c - '0';
	if (c >= 'a' && c <= 'f')
		return c - 'a' + 10;
	return -1;
}

// Plain GPIO, no driver, no pull: the state after `reset`.
static void plain(int pin)
{
	gpio_reset_pin(pin);
	gpio_pullup_dis(pin);
	gpio_pulldown_dis(pin);
}

static void level_out(int pin, int level, gpio_mode_t mode)
{
	esp_rom_gpio_pad_select_gpio(pin);
	esp_rom_gpio_connect_out_signal(pin, SIG_GPIO_OUT_IDX, false, false);
	gpio_pullup_dis(pin);
	gpio_pulldown_dis(pin);
	gpio_set_level(pin, level);
	gpio_set_direction(pin, mode);
}

static int level_in(int pin, int up, int down)
{
	esp_rom_gpio_pad_select_gpio(pin);
	gpio_set_direction(pin, GPIO_MODE_INPUT);
	if (up)
		gpio_pullup_en(pin);
	else
		gpio_pullup_dis(pin);
	if (down)
		gpio_pulldown_en(pin);
	else
		gpio_pulldown_dis(pin);
	esp_rom_delay_us(10);
	return gpio_get_level(pin);
}

static void pwm(int pin, int hz, int percent, char *answer)
{
	const ledc_timer_config_t timer = {
		.speed_mode = LEDC_LOW_SPEED_MODE,
		.duty_resolution = LEDC_TIMER_10_BIT,
		.timer_num = LEDC_TIMER_0,
		.freq_hz = (uint32_t)hz,
		.clk_cfg = LEDC_AUTO_CLK,
	};
	const ledc_channel_config_t channel = {
		.gpio_num = pin,
		.speed_mode = LEDC_LOW_SPEED_MODE,
		.channel = LEDC_CHANNEL_0,
		.timer_sel = LEDC_TIMER_0,
		.duty = (uint32_t)(percent * 1024 / 100),
	};
	esp_err_t err = ledc_timer_config(&timer);
	if (err == ESP_OK)
		err = ledc_channel_config(&channel);
	if (err != ESP_OK)
		sprintf(answer, "err failed %d", err);
	else
		strcpy(answer, "ok");
}

static void uart_tx(int pin, const char *hex, char *answer)
{
	uint8_t data[16];
	size_t n = 0;
	while (hex[0] && hex[1] && n < sizeof data) {
		int hi = hex_value(hex[0]), lo = hex_value(hex[1]);
		if (hi < 0 || lo < 0)
			break;
		data[n++] = (uint8_t)(hi * 16 + lo);
		hex += 2;
	}
	if (n == 0 || hex[0]) {
		strcpy(answer, "err bad-arg");
		return;
	}
	uart_set_pin(CELL_UART, pin, UART_PIN_NO_CHANGE, UART_PIN_NO_CHANGE, UART_PIN_NO_CHANGE);
	uart_write_bytes(CELL_UART, data, n);
	uart_wait_tx_done(CELL_UART, pdMS_TO_TICKS(100));
	strcpy(answer, "ok");
}

// Answers `ok` (ready), then `rx <hex>` with what arrived within 50 ms.
static void uart_rx(int pin, int count, char *answer)
{
	if (count < 1 || count > 16) {
		strcpy(answer, "err bad-arg");
		return;
	}
	uart_set_pin(CELL_UART, UART_PIN_NO_CHANGE, pin, UART_PIN_NO_CHANGE, UART_PIN_NO_CHANGE);
	uart_flush_input(CELL_UART);
	say("ok");
	uint8_t data[16];
	int n = uart_read_bytes(CELL_UART, data, (uint32_t)count, pdMS_TO_TICKS(50));
	char *p = answer + sprintf(answer, "rx ");
	for (int i = 0; i < n; i++)
		p += sprintf(p, "%02x", data[i]);
}

// I2C master with SCL on `pin`: one address probe (no device answers).
static void i2c(int pin, char *answer)
{
	const i2c_master_bus_config_t config = {
		.i2c_port = I2C_NUM_0,
		.scl_io_num = pin,
		.sda_io_num = partner(pin),
		.clk_source = I2C_CLK_SRC_DEFAULT,
		.glitch_ignore_cnt = 7,
		.flags.enable_internal_pullup = true,
	};
	i2c_master_bus_handle_t bus;
	esp_err_t err = i2c_new_master_bus(&config, &bus);
	if (err != ESP_OK) {
		sprintf(answer, "err failed %d", err);
		return;
	}
	err = i2c_master_probe(bus, 0x3c, 20);
	i2c_del_master_bus(bus);
	sprintf(answer, "ok %d", err);
}

// SPI2 master, 1 MHz, mode 0, one byte 0xa5. `in`: MISO on `pin` (SCLK on
// the partner), answers the byte read; else SCLK on `pin`, MOSI on the
// partner.
static void spi(int pin, int in, char *answer)
{
	const spi_bus_config_t bus = {
		.sclk_io_num = in ? partner(pin) : pin,
		.mosi_io_num = in ? -1 : partner(pin),
		.miso_io_num = in ? pin : -1,
		.quadwp_io_num = -1,
		.quadhd_io_num = -1,
	};
	const spi_device_interface_config_t device = {
		.clock_speed_hz = 1000000,
		.mode = 0,
		.spics_io_num = -1,
		.queue_size = 1,
	};
	spi_device_handle_t handle;
	esp_err_t err = spi_bus_initialize(SPI2_HOST, &bus, SPI_DMA_DISABLED);
	if (err != ESP_OK) {
		sprintf(answer, "err failed %d", err);
		return;
	}
	err = spi_bus_add_device(SPI2_HOST, &device, &handle);
	if (err != ESP_OK) {
		spi_bus_free(SPI2_HOST);
		sprintf(answer, "err failed %d", err);
		return;
	}
	spi_transaction_t t = {
		.length = 8,
		.flags = SPI_TRANS_USE_TXDATA | SPI_TRANS_USE_RXDATA,
		.tx_data = { 0xa5 },
	};
	spi_transaction_t *done;
	err = spi_device_queue_trans(handle, &t, pdMS_TO_TICKS(20));
	if (err == ESP_OK)
		err = spi_device_get_trans_result(handle, &done, pdMS_TO_TICKS(20));
	if (err != ESP_OK) {
		// A transfer still in flight keeps the bus; later SPI cells fail.
		sprintf(answer, "err timeout %d", err);
		return;
	}
	spi_bus_remove_device(handle);
	spi_bus_free(SPI2_HOST);
	if (in)
		sprintf(answer, "ok %02x", t.rx_data[0]);
	else
		strcpy(answer, "ok");
}

// Raw codes, 12 bit: attenuation 0 to 3, two conversions each (the host
// gives two voltages in the range), then one at attenuation 0 (the host
// gives a voltage above the range).
static void adc(int pin, char *answer)
{
	adc_unit_t unit;
	adc_channel_t channel;
	if (adc_oneshot_io_to_channel(pin, &unit, &channel) != ESP_OK) {
		strcpy(answer, "err not-allowed");
		return;
	}
	if (!adc_units[unit]) {
		const adc_oneshot_unit_init_cfg_t init = { .unit_id = unit };
		esp_err_t err = adc_oneshot_new_unit(&init, &adc_units[unit]);
		if (err != ESP_OK) {
			sprintf(answer, "err failed %d", err);
			return;
		}
	}
	char *p = answer + sprintf(answer, "ok");
	for (int i = 0; i < 9; i++) {
		const adc_oneshot_chan_cfg_t config = {
			.atten = (adc_atten_t)(i < 8 ? i / 2 : 0),
			.bitwidth = ADC_BITWIDTH_12,
		};
		int raw = -1;
		esp_err_t err = adc_oneshot_config_channel(adc_units[unit], channel, &config);
		if (err == ESP_OK)
			err = adc_oneshot_read(adc_units[unit], channel, &raw);
		if (err != ESP_OK) {
			sprintf(answer, "err failed %d", err);
			return;
		}
		p += sprintf(p, " %d", raw);
	}
}

// emu#074: DAC channel or touch channel of `pin`, -1: none.
static int dac_channel(int pin)
{
#if SOC_DAC_SUPPORTED
	return pin == 25 ? DAC_CHAN_0 : pin == 26 ? DAC_CHAN_1 : -1;
#else
	return -1;
#endif
}

static int touch_channel(int pin)
{
	for (int i = TOUCH_MIN_CHAN_ID; i <= TOUCH_MAX_CHAN_ID; i++)
		if (touch_sensor_channel_io_map[i] == pin)
			return i;
	return -1;
}

// Static DAC output with code 0 to 255; -1: off.
static void dac(int pin, int code, char *answer)
{
#if SOC_DAC_SUPPORTED
	static dac_oneshot_handle_t handles[2];
	const dac_oneshot_config_t config = { .chan_id = (dac_channel_t)dac_channel(pin) };
	dac_oneshot_handle_t *handle = &handles[config.chan_id];
	esp_err_t err = ESP_OK;
	if (code < 0) {
		if (*handle)
			err = dac_oneshot_del_channel(*handle);
		*handle = NULL;
	} else {
		if (!*handle)
			err = dac_oneshot_new_channel(&config, handle);
		if (err == ESP_OK)
			err = dac_oneshot_output_voltage(*handle, (uint8_t)code);
	}
	if (err != ESP_OK)
		sprintf(answer, "err failed %d", err);
#endif
}

// Cosine generator, 1 kHz for 1 ms (not modelled by lohuwika-emu: EMU017).
static void dac_tone(int pin, char *answer)
{
#if SOC_DAC_SUPPORTED
	const dac_cosine_config_t config = {
		.chan_id = (dac_channel_t)dac_channel(pin),
		.freq_hz = 1000,
		.clk_src = DAC_COSINE_CLK_SRC_DEFAULT,
		.atten = DAC_COSINE_ATTEN_DEFAULT,
		.phase = DAC_COSINE_PHASE_0,
	};
	dac_cosine_handle_t handle;
	esp_err_t err = dac_cosine_new_channel(&config, &handle);
	if (err == ESP_OK) {
		err = dac_cosine_start(handle);
		esp_rom_delay_us(1000);
		dac_cosine_stop(handle);
		dac_cosine_del_channel(handle);
	}
	if (err != ESP_OK)
		sprintf(answer, "err failed %d", err);
#endif
}

// Touch channel on `pin`: raw count of one scan started by software, of the
// scan timer (read after 5 ms), the benchmark (ESP32-S3, else 0), and 1 when
// the count is past the threshold.
static esp_err_t touch_counts(int channel, uint32_t counts[4])
{
#if CONFIG_IDF_TARGET_ESP32
	touch_sensor_sample_config_t sample =
		TOUCH_SENSOR_V1_DEFAULT_SAMPLE_CONFIG(1.0, TOUCH_VOLT_LIM_L_0V5, TOUCH_VOLT_LIM_H_1V7);
	const touch_channel_config_t config = {
		.abs_active_thresh = { 700 },
		.charge_speed = TOUCH_CHARGE_SPEED_7,
		.init_charge_volt = TOUCH_INIT_CHARGE_VOLT_DEFAULT,
		.group = TOUCH_CHAN_TRIG_GROUP_BOTH,
	};
#else
	touch_sensor_sample_config_t sample =
		TOUCH_SENSOR_V2_DEFAULT_SAMPLE_CONFIG(500, TOUCH_VOLT_LIM_L_0V5, TOUCH_VOLT_LIM_H_2V2);
	const touch_channel_config_t config = {
		.active_thresh = { 2000 },
		.charge_speed = TOUCH_CHARGE_SPEED_7,
		.init_charge_volt = TOUCH_INIT_CHARGE_VOLT_DEFAULT,
	};
#endif
	const touch_sensor_config_t controller = TOUCH_SENSOR_DEFAULT_BASIC_CONFIG(1, &sample);
	touch_sensor_handle_t sensor;
	touch_channel_handle_t handle = NULL;
	esp_err_t err = touch_sensor_new_controller(&controller, &sensor);
	if (err != ESP_OK)
		return err;
	err = touch_sensor_new_channel(sensor, channel, &config, &handle);
	if (err == ESP_OK)
		err = touch_sensor_enable(sensor);
	if (err == ESP_OK) {
		err = touch_sensor_trigger_oneshot_scanning(sensor, 100);
		if (err == ESP_OK)
			err = touch_channel_read_data(handle, TOUCH_CHAN_DATA_TYPE_RAW, &counts[0]);
		if (err == ESP_OK)
			err = touch_sensor_start_continuous_scanning(sensor);
		if (err == ESP_OK) {
			esp_rom_delay_us(5000);
			err = touch_channel_read_data(handle, TOUCH_CHAN_DATA_TYPE_RAW, &counts[1]);
#if !CONFIG_IDF_TARGET_ESP32
			if (err == ESP_OK)
				err = touch_channel_read_data(handle, TOUCH_CHAN_DATA_TYPE_BENCHMARK,
							      &counts[2]);
#endif
			touch_ll_get_active_channel_mask(&counts[3]);
			counts[3] = (counts[3] >> channel) & 1;
			touch_sensor_stop_continuous_scanning(sensor);
		}
		touch_sensor_disable(sensor);
	}
	if (handle)
		touch_sensor_del_channel(handle);
	touch_sensor_del_controller(sensor);
	return err;
}

static void touch(int pin, char *answer)
{
	uint32_t counts[4] = { 0 };
	esp_err_t err = touch_counts(touch_channel(pin), counts);
	if (err != ESP_OK)
		sprintf(answer, "err failed %d", err);
	else
		sprintf(answer, "ok %lu %lu %lu %lu", (unsigned long)counts[0],
			(unsigned long)counts[1], (unsigned long)counts[2], (unsigned long)counts[3]);
}

enum need { ANY, OUTPUT_PAD, ADC_PAD, DAC_PAD, TOUCH_PAD };

static const struct {
	const char *name;
	enum need need;
} functions[] = {
	{ "reset", ANY },	   { "input", ANY },	       { "pull-up", OUTPUT_PAD },
	{ "pull-down", OUTPUT_PAD }, { "output", OUTPUT_PAD }, { "open-drain", OUTPUT_PAD },
	{ "pwm", OUTPUT_PAD },	   { "uart-tx", OUTPUT_PAD }, { "uart-rx", ANY },
	{ "i2c", OUTPUT_PAD },	   { "spi-out", OUTPUT_PAD }, { "spi-in", ANY },
	{ "adc", ADC_PAD },	   { "push-pull", OUTPUT_PAD },
	{ "dac", DAC_PAD },	   { "touch", TOUCH_PAD },
};

static void command(char *line, char *answer)
{
	char *words[5] = { 0 };
	int n = 0;
	for (char *w = strtok(line, " "); w && n < 5; w = strtok(NULL, " "))
		words[n++] = w;
	char *end;
	long pin = n >= 2 ? strtol(words[0], &end, 10) : -1;
	if (n < 2 || *end || pin < 0) {
		strcpy(answer, "err bad-command");
		return;
	}
	const char *name = words[1];
	int f = -1;
	for (int i = 0; i < (int)(sizeof functions / sizeof functions[0]); i++)
		if (strcmp(functions[i].name, name) == 0)
			f = i;
	if (f < 0) {
		strcpy(answer, "err bad-command");
		return;
	}
	if (pin >= 64 || !(PADS & BIT64(pin))) {
		strcpy(answer, "err no-pin");
		return;
	}
	adc_unit_t unit;
	adc_channel_t channel;
	if ((functions[f].need == OUTPUT_PAD && !(OUTPUT_PADS & BIT64(pin))) ||
	    (functions[f].need == DAC_PAD && dac_channel(pin) < 0) ||
	    (functions[f].need == TOUCH_PAD && touch_channel(pin) < 0) ||
	    (functions[f].need == ADC_PAD && adc_oneshot_io_to_channel(pin, &unit, &channel) != ESP_OK)) {
		strcpy(answer, "err not-allowed");
		return;
	}
	int p = (int)pin;
	int a = n >= 3 ? atoi(words[2]) : -1, b = n >= 4 ? atoi(words[3]) : -1;
	strcpy(answer, "ok");
	if (strcmp(name, "reset") == 0) {
		plain(p);
	} else if (strcmp(name, "input") == 0) {
		sprintf(answer, "ok %d", level_in(p, 0, 0));
	} else if (strcmp(name, "pull-up") == 0) {
		sprintf(answer, "ok %d", level_in(p, 1, 0));
	} else if (strcmp(name, "pull-down") == 0) {
		sprintf(answer, "ok %d", level_in(p, 0, 1));
	} else if (strcmp(name, "output") == 0 || strcmp(name, "open-drain") == 0 ||
		   strcmp(name, "push-pull") == 0) {
		if (a != 0 && a != 1) {
			strcpy(answer, "err bad-arg");
			return;
		}
		// emu#087: open-drain and push-pull read the pad back (input on).
		int od = strcmp(name, "open-drain") == 0;
		int pp = strcmp(name, "push-pull") == 0;
		level_out(p, a,
			  od ? GPIO_MODE_INPUT_OUTPUT_OD :
			  pp ? GPIO_MODE_INPUT_OUTPUT :
				     GPIO_MODE_OUTPUT);
		if (od || pp)
			sprintf(answer, "ok %d", gpio_get_level(p));
	} else if (strcmp(name, "pwm") == 0) {
		if (a < 100 || a > 100000 || b < 1 || b > 99) {
			strcpy(answer, "err bad-arg");
			return;
		}
		pwm(p, a, b, answer);
	} else if (strcmp(name, "uart-tx") == 0) {
		uart_tx(p, n >= 3 ? words[2] : "", answer);
	} else if (strcmp(name, "uart-rx") == 0) {
		uart_rx(p, a, answer);
	} else if (strcmp(name, "i2c") == 0) {
		i2c(p, answer);
	} else if (strcmp(name, "spi-out") == 0) {
		spi(p, 0, answer);
	} else if (strcmp(name, "spi-in") == 0) {
		spi(p, 1, answer);
	} else if (strcmp(name, "dac") == 0) {
		int off = n >= 3 && strcmp(words[2], "off") == 0;
		if (n >= 3 && strcmp(words[2], "tone") == 0) {
			dac_tone(p, answer);
			return;
		}
		if (!off && (a < 0 || a > 255)) {
			strcpy(answer, "err bad-arg");
			return;
		}
		dac(p, off ? -1 : a, answer);
	} else if (strcmp(name, "touch") == 0) {
		touch(p, answer);
	} else {
		adc(p, answer);
	}
}

void lohuwika_matrix_run(void)
{
	const uart_config_t config = {
		.baud_rate = BAUD,
		.data_bits = UART_DATA_8_BITS,
		.parity = UART_PARITY_DISABLE,
		.stop_bits = UART_STOP_BITS_1,
		.flow_ctrl = UART_HW_FLOWCTRL_DISABLE,
		.source_clk = UART_SCLK_APB,
	};
	ESP_ERROR_CHECK(uart_driver_install(CONSOLE, 256, 0, 0, NULL, 0));
	ESP_ERROR_CHECK(uart_param_config(CONSOLE, &config));
	ESP_ERROR_CHECK(uart_driver_install(CELL_UART, 256, 0, 0, NULL, 0));
	ESP_ERROR_CHECK(uart_param_config(CELL_UART, &config));
	int moved = level_in(SELECT, 0, 1);
	plain(SELECT);
	if (moved)
		ESP_ERROR_CHECK(uart_set_pin(CONSOLE, ALT_TX, ALT_RX, UART_PIN_NO_CHANGE,
					     UART_PIN_NO_CHANGE));
	char ready[40];
	sprintf(ready, "matrix ready " CHIP " %s", moved ? "moved" : "default");
	say(ready);
	char line[LINE], answer[LINE];
	size_t len = 0;
	for (;;) {
		uint8_t byte;
		if (uart_read_bytes(CONSOLE, &byte, 1, portMAX_DELAY) != 1)
			continue;
		if (byte == '\r')
			continue;
		if (byte != '\n') {
			if (len < LINE - 1)
				line[len++] = (char)byte;
			continue;
		}
		line[len] = 0;
		len = 0;
		command(line, answer);
		say(answer);
	}
}
