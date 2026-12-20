/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/* ESP-NOW receiver (emu#026): prints every counter it gets. */

#include <stdio.h>
#include "esp_event.h"
#include "esp_mac.h"
#include "esp_now.h"
#include "esp_wifi.h"
#include "nvs_flash.h"

static void on_received(const esp_now_recv_info_t *info, const uint8_t *data, int len)
{
	printf("now: got %d%s rssi %d\n", data[0], info->des_addr[0] == 0xff ? " for all" : "",
	       info->rx_ctrl->rssi);
}

void app_main(void)
{
	wifi_init_config_t config = WIFI_INIT_CONFIG_DEFAULT();
	uint8_t mac[6];
	nvs_flash_init();
	esp_event_loop_create_default();
	ESP_ERROR_CHECK(esp_wifi_init(&config));
	ESP_ERROR_CHECK(esp_wifi_set_mode(WIFI_MODE_STA));
	ESP_ERROR_CHECK(esp_wifi_start());
	ESP_ERROR_CHECK(esp_now_init());
	esp_now_register_recv_cb(on_received);
	esp_wifi_get_mac(WIFI_IF_STA, mac);
	printf("now: receiver " MACSTR "\n", MAC2STR(mac));
}
