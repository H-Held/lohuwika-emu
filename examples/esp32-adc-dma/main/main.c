// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// adc_dma (emu#075): ADC1 of the ESP32 and ESP32-S3 with DMA
// (adc_continuous), 20 kHz over two channels: first GPIO34, GPIO35 (ESP32) or
// GPIO4, GPIO5 (ESP32-S3), 12 dB. Frames of 100 results. UART0 lines, two
// rounds of start and stop:
//   "start <round>"
//   "frame <results> <channel>:<count>:<min>:<max> <channel>:... <first>"
//                           (8 frames), <first>: channel of the first result
//                           in memory
//   "rate <results> <us>"   results after the 1st frame and their time
//   "stop <round>"

#include <stdio.h>
#include "esp_adc/adc_continuous.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"

#define RATE 20000
#define RESULTS 100
#define FRAMES 8

#if CONFIG_IDF_TARGET_ESP32
static const uint8_t channels[2] = { ADC_CHANNEL_6, ADC_CHANNEL_7 };
#define FORMAT ADC_DIGI_OUTPUT_FORMAT_TYPE1
#define CHANNEL(result) ((result)->type1.channel)
#define DATA(result) ((result)->type1.data)
#else
static const uint8_t channels[2] = { ADC_CHANNEL_3, ADC_CHANNEL_4 };
#define FORMAT ADC_DIGI_OUTPUT_FORMAT_TYPE2
#define CHANNEL(result) ((result)->type2.channel)
#define DATA(result) ((result)->type2.data)
#endif

static int64_t times[FRAMES];
static volatile int done;
static uint8_t data[FRAMES][RESULTS * SOC_ADC_DIGI_RESULT_BYTES];

static bool IRAM_ATTR on_frame(adc_continuous_handle_t adc, const adc_continuous_evt_data_t *event,
			       void *arg)
{
	if (done < FRAMES)
		times[done++] = esp_timer_get_time();
	return false;
}

static void print_frame(const uint8_t *frame, uint32_t length)
{
	int count[2] = { 0 }, min[2] = { 4096, 4096 }, max[2] = { -1, -1 }, other = 0;
	for (uint32_t at = 0; at < length; at += SOC_ADC_DIGI_RESULT_BYTES) {
		const adc_digi_output_data_t *result = (const void *)(frame + at);
		int value = DATA(result), i = CHANNEL(result) == channels[0] ? 0 : 1;
		if (CHANNEL(result) != channels[i]) {
			other++;
			continue;
		}
		count[i]++;
		if (value < min[i])
			min[i] = value;
		if (value > max[i])
			max[i] = value;
	}
	printf("frame %d %d:%d:%d:%d %d:%d:%d:%d %d\n", (int)(length / SOC_ADC_DIGI_RESULT_BYTES) - other,
	       channels[0], count[0], min[0], max[0], channels[1], count[1], min[1], max[1],
	       (int)CHANNEL((const adc_digi_output_data_t *)frame));
}

void app_main(void)
{
	adc_continuous_handle_t adc;
	const adc_continuous_handle_cfg_t size = {
		.max_store_buf_size = sizeof(data),
		.conv_frame_size = sizeof(data[0]),
	};
	ESP_ERROR_CHECK(adc_continuous_new_handle(&size, &adc));
	adc_digi_pattern_config_t pattern[2];
	for (int i = 0; i < 2; i++)
		pattern[i] = (adc_digi_pattern_config_t){
			.atten = ADC_ATTEN_DB_12,
			.channel = channels[i],
			.unit = ADC_UNIT_1,
			.bit_width = SOC_ADC_DIGI_MAX_BITWIDTH,
		};
	const adc_continuous_config_t config = {
		.pattern_num = 2,
		.adc_pattern = pattern,
		.sample_freq_hz = RATE,
		.conv_mode = ADC_CONV_SINGLE_UNIT_1,
		.format = FORMAT,
	};
	ESP_ERROR_CHECK(adc_continuous_config(adc, &config));
	const adc_continuous_evt_cbs_t callbacks = { .on_conv_done = on_frame };
	ESP_ERROR_CHECK(adc_continuous_register_event_callbacks(adc, &callbacks, NULL));

	for (int round = 1; round <= 2; round++) {
		done = 0;
		printf("start %d\n", round);
		ESP_ERROR_CHECK(adc_continuous_start(adc));
		for (int i = 0; i < FRAMES; i++) {
			uint32_t length = 0;
			esp_err_t err = adc_continuous_read(adc, data[i], sizeof(data[i]), &length, 100);
			if (err != ESP_OK) {
				printf("read failed %s\n", esp_err_to_name(err));
				return;
			}
		}
		ESP_ERROR_CHECK(adc_continuous_stop(adc));
		for (int i = 0; i < FRAMES; i++)
			print_frame(data[i], sizeof(data[i]));
		printf("rate %d %d\n", (FRAMES - 1) * RESULTS, (int)(times[FRAMES - 1] - times[0]));
		printf("stop %d\n", round);
	}
}
