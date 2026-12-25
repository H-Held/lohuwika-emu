/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * ESP-NOW for lohuwika-emu (emu#026): the esp_now API of ESP-IDF over the
 * mailbox of lohuwika_wifi.c. Version 1: at most 250 bytes. The bridge sends
 * the frames, acknowledges and repeats them. No encryption: a frame of an
 * encrypted peer carries a hash of PMK and LMK, the receiver drops it if its
 * own peer entry gives another one. Callbacks run in the Wi-Fi task.
 */

#include <string.h>
#include "esp_now.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "lohuwika_wifi.h"

/* Frames on the way at most, as the default TX buffers of ESP-IDF. */
#define PENDING_MAX 32
#define KEY_LEN 8

static struct {
	bool init;
	portMUX_TYPE lock;
	esp_now_peer_info_t peers[ESP_NOW_MAX_TOTAL_PEER_NUM];
	int count;
	int next; /* esp_now_fetch_peer */
	int pending;
	uint8_t pmk[ESP_NOW_KEY_LEN];
	esp_now_recv_cb_t recv;
	esp_now_send_cb_t sent;
} n = { .lock = portMUX_INITIALIZER_UNLOCKED };

static bool is_group(const uint8_t *mac)
{
	return mac[0] & 1;
}

/* With the lock held. */
static esp_now_peer_info_t *find(const uint8_t *mac)
{
	for (int i = 0; i < n.count; i++)
		if (!memcmp(n.peers[i].peer_addr, mac, ESP_NOW_ETH_ALEN))
			return &n.peers[i];
	return NULL;
}

static int encrypted_peers(void)
{
	int count = 0;
	for (int i = 0; i < n.count; i++)
		count += n.peers[i].encrypt;
	return count;
}

/* FNV-1a over PMK and LMK. */
static void key_hash(const uint8_t *lmk, uint8_t out[KEY_LEN])
{
	uint64_t hash = 0xcbf29ce484222325ull;
	for (int i = 0; i < 2 * ESP_NOW_KEY_LEN; i++) {
		hash ^= i < ESP_NOW_KEY_LEN ? n.pmk[i] : lmk[i - ESP_NOW_KEY_LEN];
		hash *= 0x100000001b3ull;
	}
	memcpy(out, &hash, KEY_LEN);
}

esp_err_t esp_now_init(void)
{
	portENTER_CRITICAL(&n.lock);
	if (!n.init) {
		n.count = n.next = n.pending = 0;
		n.recv = NULL;
		n.sent = NULL;
		memset(n.pmk, 0, sizeof(n.pmk));
		n.init = true;
	}
	portEXIT_CRITICAL(&n.lock);
	return ESP_OK;
}

esp_err_t esp_now_deinit(void)
{
	n.init = false;
	return ESP_OK;
}

esp_err_t esp_now_get_version(uint32_t *version)
{
	if (!version)
		return ESP_ERR_ESPNOW_ARG;
	*version = 1;
	return ESP_OK;
}

esp_err_t esp_now_register_recv_cb(esp_now_recv_cb_t cb)
{
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	n.recv = cb;
	return ESP_OK;
}

esp_err_t esp_now_unregister_recv_cb(void)
{
	return esp_now_register_recv_cb(NULL);
}

esp_err_t esp_now_register_send_cb(esp_now_send_cb_t cb)
{
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	n.sent = cb;
	return ESP_OK;
}

esp_err_t esp_now_unregister_send_cb(void)
{
	return esp_now_register_send_cb(NULL);
}

static esp_err_t send_to(const esp_now_peer_info_t *peer, const uint8_t *data, size_t len)
{
	uint8_t mac[ESP_NOW_ETH_ALEN];
	uint8_t head[2 + ESP_NOW_ETH_ALEN + 1 + KEY_LEN] = { C_NOW_SEND, (uint8_t)peer->ifidx };
	if (!lohuwika_wifi_up(peer->ifidx, mac))
		return ESP_ERR_ESPNOW_IF;
	if (peer->channel && peer->channel != lohuwika_wifi_channel())
		return ESP_ERR_ESPNOW_CHAN;
	portENTER_CRITICAL(&n.lock);
	bool full = n.pending >= PENDING_MAX;
	if (!full)
		n.pending++;
	portEXIT_CRITICAL(&n.lock);
	if (full)
		return ESP_ERR_ESPNOW_NO_MEM;
	memcpy(head + 2, peer->peer_addr, ESP_NOW_ETH_ALEN);
	if (peer->encrypt) {
		head[2 + ESP_NOW_ETH_ALEN] = 1;
		key_hash(peer->lmk, head + 3 + ESP_NOW_ETH_ALEN);
	}
	lohuwika_wifi_send(head, sizeof(head), data, len);
	return ESP_OK;
}

esp_err_t esp_now_send(const uint8_t *peer_addr, const uint8_t *data, size_t len)
{
	esp_now_peer_info_t peer;
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	if (!data || len == 0 || len > ESP_NOW_MAX_DATA_LEN)
		return ESP_ERR_ESPNOW_ARG;
	if (peer_addr) {
		esp_err_t err = esp_now_get_peer(peer_addr, &peer);
		return err == ESP_OK ? send_to(&peer, data, len) : err;
	}
	/* Every unicast peer; the first error counts. */
	esp_err_t first = ESP_ERR_ESPNOW_NOT_FOUND;
	bool any = false;
	for (int i = 0;; i++) {
		portENTER_CRITICAL(&n.lock);
		bool more = i < n.count;
		if (more)
			peer = n.peers[i];
		portEXIT_CRITICAL(&n.lock);
		if (!more)
			return first;
		if (is_group(peer.peer_addr))
			continue;
		esp_err_t err = send_to(&peer, data, len);
		if (!any || first == ESP_OK)
			first = err;
		any = true;
	}
}

static esp_err_t check_peer(const esp_now_peer_info_t *peer)
{
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	if (!peer || peer->channel > 14 || peer->ifidx > WIFI_IF_AP ||
	    (peer->encrypt && is_group(peer->peer_addr)))
		return ESP_ERR_ESPNOW_ARG;
	return ESP_OK;
}

esp_err_t esp_now_add_peer(const esp_now_peer_info_t *peer)
{
	esp_err_t err = check_peer(peer);
	if (err != ESP_OK)
		return err;
	portENTER_CRITICAL(&n.lock);
	if (find(peer->peer_addr))
		err = ESP_ERR_ESPNOW_EXIST;
	else if (n.count == ESP_NOW_MAX_TOTAL_PEER_NUM ||
		 (peer->encrypt && encrypted_peers() == ESP_NOW_MAX_ENCRYPT_PEER_NUM))
		err = ESP_ERR_ESPNOW_FULL;
	else
		n.peers[n.count++] = *peer;
	portEXIT_CRITICAL(&n.lock);
	return err;
}

esp_err_t esp_now_mod_peer(const esp_now_peer_info_t *peer)
{
	esp_err_t err = check_peer(peer);
	if (err != ESP_OK)
		return err;
	portENTER_CRITICAL(&n.lock);
	esp_now_peer_info_t *old = find(peer->peer_addr);
	if (!old)
		err = ESP_ERR_ESPNOW_NOT_FOUND;
	else if (peer->encrypt && !old->encrypt && encrypted_peers() == ESP_NOW_MAX_ENCRYPT_PEER_NUM)
		err = ESP_ERR_ESPNOW_FULL;
	else
		*old = *peer;
	portEXIT_CRITICAL(&n.lock);
	return err;
}

esp_err_t esp_now_del_peer(const uint8_t *peer_addr)
{
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	if (!peer_addr)
		return ESP_ERR_ESPNOW_ARG;
	portENTER_CRITICAL(&n.lock);
	esp_now_peer_info_t *peer = find(peer_addr);
	if (peer) {
		int at = peer - n.peers;
		memmove(peer, peer + 1, (size_t)(--n.count - at) * sizeof(*peer));
		if (n.next > at)
			n.next--;
	}
	portEXIT_CRITICAL(&n.lock);
	return peer ? ESP_OK : ESP_ERR_ESPNOW_NOT_FOUND;
}

esp_err_t esp_now_get_peer(const uint8_t *peer_addr, esp_now_peer_info_t *peer)
{
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	if (!peer_addr || !peer)
		return ESP_ERR_ESPNOW_ARG;
	portENTER_CRITICAL(&n.lock);
	esp_now_peer_info_t *found = find(peer_addr);
	if (found)
		*peer = *found;
	portEXIT_CRITICAL(&n.lock);
	return found ? ESP_OK : ESP_ERR_ESPNOW_NOT_FOUND;
}

/* Only unicast peers, as ESP-IDF documents it. */
esp_err_t esp_now_fetch_peer(bool from_head, esp_now_peer_info_t *peer)
{
	esp_err_t err = ESP_ERR_ESPNOW_NOT_FOUND;
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	if (!peer)
		return ESP_ERR_ESPNOW_ARG;
	portENTER_CRITICAL(&n.lock);
	if (from_head)
		n.next = 0;
	while (n.next < n.count && err != ESP_OK) {
		const esp_now_peer_info_t *found = &n.peers[n.next++];
		if (!is_group(found->peer_addr)) {
			*peer = *found;
			err = ESP_OK;
		}
	}
	portEXIT_CRITICAL(&n.lock);
	return err;
}

bool esp_now_is_peer_exist(const uint8_t *peer_addr)
{
	esp_now_peer_info_t peer;
	return esp_now_get_peer(peer_addr, &peer) == ESP_OK;
}

esp_err_t esp_now_get_peer_num(esp_now_peer_num_t *num)
{
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	if (!num)
		return ESP_ERR_ESPNOW_ARG;
	portENTER_CRITICAL(&n.lock);
	num->total_num = n.count;
	num->encrypt_num = encrypted_peers();
	portEXIT_CRITICAL(&n.lock);
	return ESP_OK;
}

esp_err_t esp_now_set_pmk(const uint8_t *pmk)
{
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	if (!pmk)
		return ESP_ERR_ESPNOW_ARG;
	memcpy(n.pmk, pmk, sizeof(n.pmk));
	return ESP_OK;
}

/* Without effect: no power save, always 1 Mbit/s. */
esp_err_t esp_now_set_wake_window(uint16_t window)
{
	return n.init ? ESP_OK : ESP_ERR_ESPNOW_NOT_INIT;
}

esp_err_t esp_now_set_peer_rate_config(const uint8_t *peer_addr, esp_now_rate_config_t *config)
{
	if (!n.init)
		return ESP_ERR_ESPNOW_NOT_INIT;
	if (!peer_addr || !config)
		return ESP_ERR_ESPNOW_ARG;
	return esp_now_is_peer_exist(peer_addr) ? ESP_OK : ESP_ERR_ESPNOW_NOT_FOUND;
}

/* Type, source, destination, RSSI, channel, key flag, key, data. */
void lohuwika_now_rx(const uint8_t *msg, size_t len)
{
	enum { SRC = 1, DST = 7, RSSI = 13, CHANNEL = 14, FLAG = 15, KEY = 16, DATA = KEY + KEY_LEN };
	uint8_t src[ESP_NOW_ETH_ALEN], dst[ESP_NOW_ETH_ALEN], key[KEY_LEN];
	esp_now_peer_info_t peer;
	if (len <= DATA || !n.init || !n.recv)
		return;
	memcpy(src, msg + SRC, sizeof(src));
	memcpy(dst, msg + DST, sizeof(dst));
	bool keyed = esp_now_get_peer(src, &peer) == ESP_OK && peer.encrypt;
	if (msg[FLAG]) {
		if (!keyed)
			return;
		key_hash(peer.lmk, key);
		if (memcmp(key, msg + KEY, KEY_LEN))
			return;
	} else if (keyed && !is_group(dst)) {
		return;
	}
	wifi_pkt_rx_ctrl_t ctrl = { 0 };
	ctrl.rssi = (int8_t)msg[RSSI];
	ctrl.channel = msg[CHANNEL];
	ctrl.sig_len = len - DATA + 43 + (msg[FLAG] ? 16 : 0);
	ctrl.timestamp = (uint32_t)esp_timer_get_time();
	esp_now_recv_info_t info = { .src_addr = src, .des_addr = dst, .rx_ctrl = &ctrl };
	n.recv(&info, msg + DATA, (int)(len - DATA));
}

/* Type, interface, destination, status. */
void lohuwika_now_sent(const uint8_t *msg, size_t len)
{
	uint8_t src[ESP_NOW_ETH_ALEN] = { 0 }, dst[ESP_NOW_ETH_ALEN];
	if (len != 9 || !n.init)
		return;
	portENTER_CRITICAL(&n.lock);
	if (n.pending)
		n.pending--;
	portEXIT_CRITICAL(&n.lock);
	if (!n.sent)
		return;
	memcpy(dst, msg + 2, sizeof(dst));
	lohuwika_wifi_up((wifi_interface_t)msg[1], src);
	wifi_tx_status_t status = msg[8] ? WIFI_SEND_FAIL : WIFI_SEND_SUCCESS;
	esp_now_send_info_t info = {
		.des_addr = dst,
		.src_addr = src,
		.ifidx = (wifi_interface_t)msg[1],
		.rate = WIFI_PHY_RATE_1M_L,
		.tx_status = status,
	};
	n.sent(&info, (esp_now_send_status_t)status);
}
