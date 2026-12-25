// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// adc (emu#047): one-shot ADC of the ESP32 and ESP32-S3. Every 50 ms one
// conversion per attenuation (0: 0 dB, 1: 2.5 dB, 2: 6 dB, 3: 12 dB) on one
// pin of each unit: ADC1 GPIO34 (ESP32) or GPIO4 (ESP32-S3), ADC2 GPIO4 or
// GPIO11. UART0 lines: "<unit> <attenuation> <code> <mV>", mV from ESP-IDF's
// calibration, -1 without one; first "width9 <code>" (ESP32, ADC1, 12 dB,
// 9 bit) and "read <us>", the time of one adc_oneshot_read().

#include <stdio.h>
#include "esp_adc/adc_cali_scheme.h"
#include "esp_adc/adc_oneshot.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"

#if CONFIG_IDF_TARGET_ESP32
static const adc_channel_t channels[2] = { ADC_CHANNEL_6, ADC_CHANNEL_0 };
#else
static const adc_channel_t channels[2] = { ADC_CHANNEL_3, ADC_CHANNEL_0 };
#endif

static adc_oneshot_unit_handle_t units[2];
static adc_cali_handle_t calibration[2][4];

static int read_code(int unit, adc_atten_t atten, adc_bitwidth_t width)
{
	const adc_oneshot_chan_cfg_t config = { .atten = atten, .bitwidth = width };
	int code;
	ESP_ERROR_CHECK(adc_oneshot_config_channel(units[unit], channels[unit], &config));
	ESP_ERROR_CHECK(adc_oneshot_read(units[unit], channels[unit], &code));
	return code;
}

static void calibrate(int unit, adc_atten_t atten)
{
#if ADC_CALI_SCHEME_LINE_FITTING_SUPPORTED
	const adc_cali_line_fitting_config_t config = {
		.unit_id = unit,
		.atten = atten,
		.bitwidth = ADC_BITWIDTH_DEFAULT,
		.default_vref = 1100,
	};
	adc_cali_create_scheme_line_fitting(&config, &calibration[unit][atten]);
#else
	const adc_cali_curve_fitting_config_t config = {
		.unit_id = unit,
		.chan = channels[unit],
		.atten = atten,
		.bitwidth = ADC_BITWIDTH_DEFAULT,
	};
	adc_cali_create_scheme_curve_fitting(&config, &calibration[unit][atten]);
#endif
}

void app_main(void)
{
	for (int unit = 0; unit < 2; unit++) {
		const adc_oneshot_unit_init_cfg_t config = { .unit_id = unit };
		ESP_ERROR_CHECK(adc_oneshot_new_unit(&config, &units[unit]));
		for (int atten = 0; atten < 4; atten++)
			calibrate(unit, atten);
	}
#if CONFIG_IDF_TARGET_ESP32
	printf("width9 %d\n", read_code(0, ADC_ATTEN_DB_12, ADC_BITWIDTH_9));
#endif
	read_code(0, ADC_ATTEN_DB_12, ADC_BITWIDTH_DEFAULT);
	int code;
	int64_t start = esp_timer_get_time();
	ESP_ERROR_CHECK(adc_oneshot_read(units[0], channels[0], &code));
	printf("read %d\n", (int)(esp_timer_get_time() - start));
	for (;;) {
		for (int unit = 0; unit < 2; unit++) {
			for (int atten = 0; atten < 4; atten++) {
				int mv = -1;
				code = read_code(unit, atten, ADC_BITWIDTH_DEFAULT);
				if (calibration[unit][atten])
					adc_cali_raw_to_voltage(calibration[unit][atten], code, &mv);
				printf("%d %d %d %d\n", unit + 1, atten, code, mv);
			}
		}
		vTaskDelay(pdMS_TO_TICKS(50));
	}
}
