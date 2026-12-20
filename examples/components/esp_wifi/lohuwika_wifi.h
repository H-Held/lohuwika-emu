/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/* Between lohuwika_wifi.c (mailbox, esp_wifi API) and esp_now.c (emu#026). */

#ifndef LOHUWIKA_WIFI_SHIM_H
#define LOHUWIKA_WIFI_SHIM_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include "esp_wifi_types.h"

enum {
	C_NOW_SEND = 0x08,
	E_NOW_RX = 0x87,
	E_NOW_SENT = 0x88,
};

/* Message to the bridge: `head`, then `body`. */
void lohuwika_wifi_send(const uint8_t *head, size_t head_len, const uint8_t *body, size_t body_len);
/* The interface is started; its address. */
bool lohuwika_wifi_up(wifi_interface_t ifx, uint8_t mac[6]);
/* Current channel. */
uint8_t lohuwika_wifi_channel(void);

/* Messages E_NOW_RX and E_NOW_SENT, called by the Wi-Fi task. */
void lohuwika_now_rx(const uint8_t *msg, size_t len);
void lohuwika_now_sent(const uint8_t *msg, size_t len);

#endif
