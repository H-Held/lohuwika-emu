/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * Wi-Fi and sleep (emu#073): joins the access point "lohuwika-lab" (WPA2-PSK,
 * as examples/esp32s3-wifi-http/cosim.toml), then without esp_wifi_stop:
 * light sleep 300 ms, light sleep 7 s (longer than the beacon timeout of
 * 6 s), deep sleep 1 s. After the deep sleep the chip boots again and joins
 * again. A variable in RTC memory counts the boots. Plain ESP-IDF code: only
 * the build uses the esp_wifi shim.
 *
 * UART0 lines: "boot <n>", "wifi: disconnected <reason>" (then it joins
 * again), "wifi: got ip <a.b.c.d>", "light <ms>" before a light sleep,
 * "woke <cause>" after it (4: timer), "linked <0|1>" (esp_wifi_sta_get_ap_info
 * 500 ms after the first wake-up), "deep" before the deep sleep, "done" after
 * the join of the second boot, "timeout" if a join takes over 10 s.
 */

#include <stdio.h>
#include "esp_attr.h"
#include "esp_event.h"
#include "esp_netif.h"
#include "esp_sleep.h"
#include "esp_wifi.h"
#include "freertos/FreeRTOS.h"
#include "freertos/event_groups.h"
#include "nvs_flash.h"

#define SSID "lohuwika-lab"
#define PASSWORD "emulated-psk"
#define GOT_IP BIT0

static RTC_DATA_ATTR unsigned boots;
static EventGroupHandle_t events;

static void on_event(void *arg, esp_event_base_t base, int32_t id, void *data)
{
	if (base == WIFI_EVENT && id == WIFI_EVENT_STA_START) {
		esp_wifi_connect();
	} else if (base == WIFI_EVENT && id == WIFI_EVENT_STA_DISCONNECTED) {
		wifi_event_sta_disconnected_t *ev = data;
		printf("wifi: disconnected %d\n", ev->reason);
		esp_wifi_connect();
	} else if (base == IP_EVENT && id == IP_EVENT_STA_GOT_IP) {
		ip_event_got_ip_t *ev = data;
		printf("wifi: got ip " IPSTR "\n", IP2STR(&ev->ip_info.ip));
		xEventGroupSetBits(events, GOT_IP);
	}
}

/* Waits for an address; false after 10 s. */
static bool joined(void)
{
	EventBits_t bits = xEventGroupWaitBits(events, GOT_IP, pdTRUE, pdFALSE, pdMS_TO_TICKS(10000));
	if (!(bits & GOT_IP)) {
		printf("timeout\n");
		return false;
	}
	return true;
}

static void light_sleep(unsigned ms)
{
	printf("light %u\n", ms);
	fflush(stdout);
	esp_sleep_enable_timer_wakeup((uint64_t)ms * 1000);
	esp_light_sleep_start();
	printf("woke %d\n", esp_sleep_get_wakeup_cause());
}

void app_main(void)
{
	boots++;
	printf("boot %u\n", boots);
	if (nvs_flash_init() != ESP_OK) {
		nvs_flash_erase();
		nvs_flash_init();
	}
	events = xEventGroupCreate();
	ESP_ERROR_CHECK(esp_netif_init());
	ESP_ERROR_CHECK(esp_event_loop_create_default());
	esp_netif_create_default_wifi_sta();
	wifi_init_config_t init = WIFI_INIT_CONFIG_DEFAULT();
	ESP_ERROR_CHECK(esp_wifi_init(&init));
	ESP_ERROR_CHECK(esp_event_handler_register(WIFI_EVENT, ESP_EVENT_ANY_ID, on_event, NULL));
	ESP_ERROR_CHECK(esp_event_handler_register(IP_EVENT, IP_EVENT_STA_GOT_IP, on_event, NULL));
	wifi_config_t config = {
		.sta = { .ssid = SSID, .password = PASSWORD,
			 .threshold.authmode = WIFI_AUTH_WPA2_PSK },
	};
	ESP_ERROR_CHECK(esp_wifi_set_mode(WIFI_MODE_STA));
	ESP_ERROR_CHECK(esp_wifi_set_config(WIFI_IF_STA, &config));
	ESP_ERROR_CHECK(esp_wifi_start());
	if (!joined())
		return;
	if (boots > 1) {
		printf("done\n");
		fflush(stdout);
		return;
	}

	light_sleep(300);
	vTaskDelay(pdMS_TO_TICKS(500));
	wifi_ap_record_t ap;
	printf("linked %d\n", esp_wifi_sta_get_ap_info(&ap) == ESP_OK);

	light_sleep(7000);
	if (!joined())
		return;

	esp_sleep_enable_timer_wakeup(1000 * 1000);
	printf("deep\n");
	fflush(stdout);
	esp_deep_sleep_start();
}
