// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// adc_wifi (emu#075), ESP32: ADC2 (GPIO4) and ADC1 (GPIO34) before, between
// and after esp_wifi_start() and esp_wifi_stop(), two rounds. On the chip
// Wi-Fi needs ADC2. UART0 lines: "<step> <unit> <error> <code>", step
// "before", "wifi" or "after", code -1 on an error; "done" at the end.

#include <stdio.h>
#include "esp_adc/adc_oneshot.h"
#include "esp_event.h"
#include "esp_netif.h"
#include "esp_wifi.h"
#include "nvs_flash.h"

static const adc_channel_t channels[2] = { ADC_CHANNEL_6, ADC_CHANNEL_0 };
static adc_oneshot_unit_handle_t units[2];

static void read_both(const char *step)
{
	for (int unit = 0; unit < 2; unit++) {
		int code = -1;
		esp_err_t err = adc_oneshot_read(units[unit], channels[unit], &code);
		printf("%s %d %s %d\n", step, unit + 1, esp_err_to_name(err), err == ESP_OK ? code : -1);
	}
}

void app_main(void)
{
	if (nvs_flash_init() != ESP_OK) {
		nvs_flash_erase();
		nvs_flash_init();
	}
	ESP_ERROR_CHECK(esp_netif_init());
	ESP_ERROR_CHECK(esp_event_loop_create_default());
	esp_netif_create_default_wifi_sta();
	const wifi_init_config_t init = WIFI_INIT_CONFIG_DEFAULT();
	ESP_ERROR_CHECK(esp_wifi_init(&init));
	ESP_ERROR_CHECK(esp_wifi_set_mode(WIFI_MODE_STA));
	for (int unit = 0; unit < 2; unit++) {
		const adc_oneshot_unit_init_cfg_t config = { .unit_id = unit };
		const adc_oneshot_chan_cfg_t channel = { .atten = ADC_ATTEN_DB_12,
							 .bitwidth = ADC_BITWIDTH_DEFAULT };
		ESP_ERROR_CHECK(adc_oneshot_new_unit(&config, &units[unit]));
		ESP_ERROR_CHECK(adc_oneshot_config_channel(units[unit], channels[unit], &channel));
	}
	for (int round = 0; round < 2; round++) {
		read_both("before");
		ESP_ERROR_CHECK(esp_wifi_start());
		read_both("wifi");
		ESP_ERROR_CHECK(esp_wifi_stop());
		read_both("after");
	}
	printf("done\n");
}
