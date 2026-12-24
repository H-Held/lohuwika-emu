/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * Bluetooth LE sensor (emu#027), ESP32 and ESP32-S3: NimBLE advertises as
 * "sensor". Characteristics of service 0xfff0: 0x2a19 read (87), 0xfff1
 * notify (a counter every 100 ms), 0xfff2 write (printed). Output on UART0.
 * GPIO4 low at start (pull-up inside): no advertising.
 */

#include <stdio.h>
#include "driver/gpio.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "host/ble_hs.h"
#include "nimble/nimble_port.h"
#include "nimble/nimble_port_freertos.h"
#include "nvs_flash.h"
#include "services/gap/ble_svc_gap.h"
#include "services/gatt/ble_svc_gatt.h"

#define NAME "sensor"
#define LEVEL 87
#define QUIET_PIN GPIO_NUM_4

static uint16_t notify_handle;
static volatile uint16_t connection = BLE_HS_CONN_HANDLE_NONE;
static volatile bool subscribed;

static int access_cb(uint16_t conn, uint16_t attr, struct ble_gatt_access_ctxt *ctxt, void *arg)
{
	if (ctxt->op == BLE_GATT_ACCESS_OP_READ_CHR) {
		uint8_t level = LEVEL;
		return os_mbuf_append(ctxt->om, &level, 1) ? BLE_ATT_ERR_INSUFFICIENT_RES : 0;
	}
	if (ctxt->op == BLE_GATT_ACCESS_OP_WRITE_CHR) {
		uint8_t value[32];
		uint16_t len;
		if (ble_hs_mbuf_to_flat(ctxt->om, value, sizeof value, &len))
			return BLE_ATT_ERR_INVALID_ATTR_VALUE_LEN;
		printf("ble: written");
		for (int i = 0; i < len; i++)
			printf(" %02x", value[i]);
		printf("\n");
		return 0;
	}
	return BLE_ATT_ERR_UNLIKELY;
}

static const struct ble_gatt_svc_def services[] = {
	{
		.type = BLE_GATT_SVC_TYPE_PRIMARY,
		.uuid = BLE_UUID16_DECLARE(0xfff0),
		.characteristics = (struct ble_gatt_chr_def[]){
			{ .uuid = BLE_UUID16_DECLARE(0x2a19), .access_cb = access_cb, .flags = BLE_GATT_CHR_F_READ },
			{ .uuid = BLE_UUID16_DECLARE(0xfff1), .access_cb = access_cb, .flags = BLE_GATT_CHR_F_NOTIFY,
			  .val_handle = &notify_handle },
			{ .uuid = BLE_UUID16_DECLARE(0xfff2), .access_cb = access_cb, .flags = BLE_GATT_CHR_F_WRITE },
			{ 0 },
		},
	},
	{ 0 },
};

static void advertise(void);

static int gap_cb(struct ble_gap_event *event, void *arg)
{
	switch (event->type) {
	case BLE_GAP_EVENT_CONNECT:
		printf("ble: connected status %d\n", event->connect.status);
		if (event->connect.status == 0)
			connection = event->connect.conn_handle;
		else
			advertise();
		break;
	case BLE_GAP_EVENT_DISCONNECT:
		/* HCI reasons come as 0x200 + reason. */
		printf("ble: disconnected reason 0x%02x\n", event->disconnect.reason & 0xff);
		connection = BLE_HS_CONN_HANDLE_NONE;
		subscribed = false;
		advertise();
		break;
	case BLE_GAP_EVENT_SUBSCRIBE:
		if (event->subscribe.attr_handle == notify_handle)
			subscribed = event->subscribe.cur_notify;
		break;
	default:
		break;
	}
	return 0;
}

static void advertise(void)
{
	struct ble_hs_adv_fields fields = { 0 };
	struct ble_gap_adv_params params = {
		.conn_mode = BLE_GAP_CONN_MODE_UND,
		.disc_mode = BLE_GAP_DISC_MODE_GEN,
		.itvl_min = BLE_GAP_ADV_ITVL_MS(100),
		.itvl_max = BLE_GAP_ADV_ITVL_MS(100),
	};
	fields.flags = BLE_HS_ADV_F_DISC_GEN | BLE_HS_ADV_F_BREDR_UNSUP;
	fields.name = (const uint8_t *)NAME;
	fields.name_len = sizeof NAME - 1;
	fields.name_is_complete = 1;
	int rc = ble_gap_adv_set_fields(&fields);
	if (rc == 0)
		rc = ble_gap_adv_start(BLE_OWN_ADDR_PUBLIC, NULL, BLE_HS_FOREVER, &params, gap_cb, NULL);
	printf("ble: advertising rc %d\n", rc);
}

static void on_sync(void)
{
	/* The simulated controller has LE 1M only: "unknown command", 0x201. */
	int rc = ble_gap_set_prefered_default_le_phy(BLE_GAP_LE_PHY_2M_MASK, BLE_GAP_LE_PHY_2M_MASK);
	printf("ble: phy rc 0x%x\n", rc);
	if (gpio_get_level(QUIET_PIN))
		advertise();
	else
		printf("ble: quiet\n");
}

static void host_task(void *arg)
{
	nimble_port_run();
	nimble_port_freertos_deinit();
}

void app_main(void)
{
	gpio_config_t quiet = {
		.pin_bit_mask = 1ull << QUIET_PIN,
		.mode = GPIO_MODE_INPUT,
		.pull_up_en = GPIO_PULLUP_ENABLE,
	};
	gpio_config(&quiet);
	nvs_flash_init();
	esp_err_t err = nimble_port_init();
	printf("ble: init %s\n", esp_err_to_name(err));
	if (err != ESP_OK)
		return;
	ble_hs_cfg.sync_cb = on_sync;
	ble_svc_gap_init();
	ble_svc_gatt_init();
	ble_svc_gap_device_name_set(NAME);
	ble_gatts_count_cfg(services);
	ble_gatts_add_svcs(services);
	nimble_port_freertos_init(host_task);
	for (uint8_t counter = 0;;) {
		vTaskDelay(pdMS_TO_TICKS(100));
		if (!subscribed)
			continue;
		counter++;
		struct os_mbuf *om = ble_hs_mbuf_from_flat(&counter, 1);
		ble_gatts_notify_custom(connection, notify_handle, om);
	}
}
