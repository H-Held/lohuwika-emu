/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * ESP-NOW with keys on channel 6 (emu#026), one firmware for both boards: the
 * endpoint (station address 0) sends, the other one receives. Also the peer
 * list and its errors.
 */

#include <stdio.h>
#include <string.h>
#include "esp_event.h"
#include "esp_now.h"
#include "esp_wifi.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "nvs_flash.h"

static const uint8_t receiver[6] = { 0x02, 0x4d, 0x53, 0x01, 0x00, 0x04 };
static const uint8_t sender[6] = { 0 };

static void on_sent(const esp_now_send_info_t *info, esp_now_send_status_t status)
{
	printf("now: %s\n", status == ESP_NOW_SEND_SUCCESS ? "sent" : "failed");
}

static void on_received(const esp_now_recv_info_t *info, const uint8_t *data, int len)
{
	printf("now: got %.*s on channel %d\n", len, (const char *)data, info->rx_ctrl->channel);
}

static void say(const char *what, esp_err_t err)
{
	printf("now: %s %s\n", what, esp_err_to_name(err));
}

static void peer_list(void)
{
	esp_now_peer_info_t peer = { .ifidx = WIFI_IF_STA, .encrypt = true };
	esp_now_peer_num_t num;
	esp_err_t err = ESP_OK;
	memset(peer.peer_addr, 0xff, 6);
	say("key for all", esp_now_add_peer(&peer));
	memset(peer.peer_addr, 2, 6);
	for (int i = 0; i < 6; i++) {
		peer.peer_addr[5] = i;
		err = err == ESP_OK ? esp_now_add_peer(&peer) : err;
	}
	say("6 keys", err);
	say("again", esp_now_add_peer(&peer));
	peer.peer_addr[5] = 6;
	say("7th key", esp_now_add_peer(&peer));
	peer.encrypt = false;
	for (int i = 6; i < 20; i++) {
		peer.peer_addr[5] = i;
		err = err == ESP_OK ? esp_now_add_peer(&peer) : err;
	}
	say("20 peers", err);
	peer.peer_addr[5] = 20;
	say("21st peer", esp_now_add_peer(&peer));
	esp_now_get_peer_num(&num);
	printf("now: %d peers, %d keys\n", num.total_num, num.encrypt_num);
	while (esp_now_fetch_peer(true, &peer) == ESP_OK)
		esp_now_del_peer(peer.peer_addr);
	say("deleted", esp_now_del_peer(peer.peer_addr));
}

static void send(esp_now_peer_info_t *peer, const char *text, const char *key, uint8_t channel)
{
	peer->encrypt = key != NULL;
	peer->channel = channel;
	if (key)
		memcpy(peer->lmk, key, sizeof(peer->lmk));
	esp_now_mod_peer(peer);
	esp_err_t err = esp_now_send(peer->peer_addr, (const uint8_t *)text, strlen(text));
	if (err != ESP_OK)
		say(text, err);
	vTaskDelay(pdMS_TO_TICKS(50));
}

void app_main(void)
{
	wifi_init_config_t config = WIFI_INIT_CONFIG_DEFAULT();
	esp_now_peer_info_t peer = { .ifidx = WIFI_IF_STA, .encrypt = true };
	uint8_t mac[6], channel;
	wifi_second_chan_t second;
	nvs_flash_init();
	esp_event_loop_create_default();
	ESP_ERROR_CHECK(esp_wifi_init(&config));
	ESP_ERROR_CHECK(esp_wifi_set_mode(WIFI_MODE_STA));
	ESP_ERROR_CHECK(esp_wifi_start());
	ESP_ERROR_CHECK(esp_now_init());
	esp_now_register_send_cb(on_sent);
	esp_now_register_recv_cb(on_received);
	esp_wifi_get_mac(WIFI_IF_STA, mac);
	bool sends = !memcmp(mac, sender, 6);

	if (sends) {
		say("channel 14", esp_wifi_set_channel(14, WIFI_SECOND_CHAN_NONE));
		peer_list();
	}
	esp_wifi_set_channel(6, WIFI_SECOND_CHAN_NONE);
	esp_wifi_get_channel(&channel, &second);
	printf("now: channel %d\n", channel);
	memcpy(peer.peer_addr, sends ? receiver : sender, 6);
	memcpy(peer.lmk, "key A 4567890123", 16);
	ESP_ERROR_CHECK(esp_now_add_peer(&peer));
	if (!sends)
		return;
	vTaskDelay(pdMS_TO_TICKS(200));
	send(&peer, "right key", "key A 4567890123", 6);
	send(&peer, "wrong key", "key B 4567890123", 0);
	send(&peer, "no key", NULL, 0);
	send(&peer, "channel 1", "key A 4567890123", 1);
	send(&peer, "right again", "key A 4567890123", 0);
	printf("now: done\n");
}
