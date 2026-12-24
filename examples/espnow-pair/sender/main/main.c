/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * ESP-NOW sender (emu#026): a counter every 100 ms to the receiver, or to
 * everyone with GPIO4 low at the start. Prints what the send callback says.
 */

#include <stdio.h>
#include <string.h>
#include "driver/gpio.h"
#include "esp_event.h"
#include "esp_now.h"
#include "esp_wifi.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "nvs_flash.h"

#define ALL_PIN GPIO_NUM_4

/* Default address of the first [[radio.board]]. */
static const uint8_t receiver[6] = { 0x02, 0x4d, 0x53, 0x01, 0x00, 0x04 };
static const uint8_t everyone[6] = { 0xff, 0xff, 0xff, 0xff, 0xff, 0xff };

static void on_sent(const esp_now_send_info_t *info, esp_now_send_status_t status)
{
	printf("now: %s\n", status == ESP_NOW_SEND_SUCCESS ? "sent" : "failed");
}

void app_main(void)
{
	static uint8_t big[ESP_NOW_MAX_DATA_LEN + 1];
	wifi_init_config_t config = WIFI_INIT_CONFIG_DEFAULT();
	gpio_config_t pin = {
		.pin_bit_mask = 1ull << ALL_PIN,
		.mode = GPIO_MODE_INPUT,
		.pull_up_en = GPIO_PULLUP_ENABLE,
	};
	gpio_config(&pin);
	nvs_flash_init();
	esp_event_loop_create_default();
	ESP_ERROR_CHECK(esp_wifi_init(&config));
	ESP_ERROR_CHECK(esp_wifi_set_mode(WIFI_MODE_STA));
	ESP_ERROR_CHECK(esp_wifi_start());
	ESP_ERROR_CHECK(esp_now_init());
	esp_now_register_send_cb(on_sent);

	esp_now_peer_info_t peer = { .ifidx = WIFI_IF_STA };
	memcpy(peer.peer_addr, gpio_get_level(ALL_PIN) ? receiver : everyone, 6);
	/* What ESP-IDF says to wrong use. */
	printf("now: no peer %s\n", esp_err_to_name(esp_now_send(peer.peer_addr, big, 1)));
	ESP_ERROR_CHECK(esp_now_add_peer(&peer));
	printf("now: 251 bytes %s\n", esp_err_to_name(esp_now_send(peer.peer_addr, big, sizeof(big))));

	TickType_t last = xTaskGetTickCount();
	for (uint8_t counter = 0;; counter++) {
		vTaskDelayUntil(&last, pdMS_TO_TICKS(100));
		esp_err_t err = esp_now_send(peer.peer_addr, &counter, 1);
		if (err != ESP_OK)
			printf("now: %s\n", esp_err_to_name(err));
	}
}
