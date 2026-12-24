/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * NimBLE transport for lohuwika-emu (emu#027): HCI packets go through the
 * emulator's second lohuwika-wifi mailbox (qemu/hooks/lohuwika_wifi.h) to the
 * simulated controller in the bridge (bridge/src/ble/). A message is the
 * byte 0xb0 and an H4 packet, or 0xb0, 0 and the device address, which
 * starts the controller.
 */

#include <string.h>
#include "esp_attr.h"
#include "esp_intr_alloc.h"
#include "esp_log.h"
#include "esp_mac.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "nimble/hci_common.h"
#include "nimble/transport.h"
#include "nimble/transport_impl.h"
#include "os/os_mbuf.h"
#include "sdkconfig.h"
#include "soc/interrupts.h"

#if CONFIG_IDF_TARGET_ESP32
#define BASE 0x3ff73100u
#elif CONFIG_IDF_TARGET_ESP32S3
#define BASE 0x60033100u
#else
#error "lohuwika_ble: ESP32 and ESP32-S3 only"
#endif

#define REG(offset) (*(volatile uint32_t *)(BASE + (offset)))
#define R_ID REG(0x00)
#define R_INT_ENA REG(0x0c)
#define R_TX_LEN REG(0x20)
#define R_TX_DATA REG(0x24)
#define R_TX_GO REG(0x28)
#define R_RX_LEN REG(0x30)
#define R_RX_DATA REG(0x34)
#define R_RX_POP REG(0x38)

#define MAILBOX_ID 0x4d535746u
#define TAG_BLE 0xb0
#define H4_COMMAND 1
#define H4_ACL 2
#define H4_EVENT 4
/* Tag, H4 type, ACL header, longest ACL packet. */
#define PACKET_MAX (2 + 4 + 255 + 4)

static const char *TAG = "lohuwika_ble";
static portMUX_TYPE lock = portMUX_INITIALIZER_UNLOCKED;
static TaskHandle_t task;
static intr_handle_t intr;

static void send(const uint8_t *msg, size_t len)
{
	portENTER_CRITICAL(&lock);
	R_TX_LEN = len;
	for (size_t i = 0; i < len; i += 4) {
		uint32_t word = 0;
		for (size_t k = 0; k < 4 && i + k < len; k++)
			word |= (uint32_t)msg[i + k] << (8 * k);
		R_TX_DATA = word;
	}
	R_TX_GO = 1;
	portEXIT_CRITICAL(&lock);
}

static size_t receive(uint8_t *msg)
{
	portENTER_CRITICAL(&lock);
	uint32_t len = R_RX_LEN;
	if (len > PACKET_MAX)
		len = PACKET_MAX;
	for (uint32_t i = 0; i < len; i += 4) {
		uint32_t word = R_RX_DATA;
		for (uint32_t k = 0; k < 4 && i + k < len; k++)
			msg[i + k] = (uint8_t)(word >> (8 * k));
	}
	if (len)
		R_RX_POP = 1;
	portEXIT_CRITICAL(&lock);
	return len;
}

static void event_to_host(const uint8_t *event, size_t len)
{
	bool report = event[0] == BLE_HCI_EVCODE_LE_META && len > 2 &&
		      event[2] == BLE_HCI_LE_SUBEV_ADV_RPT;
	if (len > MYNEWT_VAL(BLE_TRANSPORT_EVT_SIZE))
		return;
	uint8_t *buf = ble_transport_alloc_evt(report);
	/* Advertising reports may be lost, other events may not. */
	while (!buf && !report) {
		vTaskDelay(1);
		buf = ble_transport_alloc_evt(0);
	}
	if (!buf)
		return;
	memcpy(buf, event, len);
	ble_transport_to_hs_evt(buf);
}

static void acl_to_host(const uint8_t *data, size_t len)
{
	struct os_mbuf *om;
	while (!(om = ble_transport_alloc_acl_from_ll()))
		vTaskDelay(1);
	if (os_mbuf_append(om, data, len) != 0) {
		os_mbuf_free_chain(om);
		return;
	}
	ble_transport_to_hs_acl(om);
}

static void ble_task(void *arg)
{
	static uint8_t msg[PACKET_MAX];
	size_t len;
	for (;;) {
		while ((len = receive(msg)) > 0) {
			if (len > 4 && msg[1] == H4_EVENT)
				event_to_host(msg + 2, len - 2);
			else if (len > 6 && msg[1] == H4_ACL)
				acl_to_host(msg + 2, len - 2);
		}
		R_INT_ENA = 1;
		ulTaskNotifyTake(pdTRUE, portMAX_DELAY);
	}
}

static void IRAM_ATTR ble_isr(void *arg)
{
	BaseType_t woken = pdFALSE;
	R_INT_ENA = 0;
	vTaskNotifyGiveFromISR(task, &woken);
	portYIELD_FROM_ISR(woken);
}

void ble_transport_ll_init(void)
{
	if (R_ID != MAILBOX_ID) {
		ESP_LOGE(TAG, "no lohuwika-wifi device; serve with --radio <cosim.toml>");
		return;
	}
	uint8_t mac[6];
	uint8_t open[8] = { TAG_BLE, 0 };
	esp_read_mac(mac, ESP_MAC_BT);
	for (int i = 0; i < 6; i++)
		open[2 + i] = mac[5 - i];
	/* The interrupt stays off until ble_task turns it on. */
	if (esp_intr_alloc(ETS_BT_MAC_INTR_SOURCE, ESP_INTR_FLAG_LEVEL1, ble_isr, NULL, &intr) != ESP_OK) {
		ESP_LOGE(TAG, "no interrupt");
		return;
	}
	if (xTaskCreate(ble_task, "lohuwika_ble", 3072, NULL, configMAX_PRIORITIES - 2, &task) != pdPASS) {
		ESP_LOGE(TAG, "no memory");
		esp_intr_free(intr);
		task = NULL;
		return;
	}
	send(open, sizeof open);
}

void ble_transport_ll_deinit(void)
{
	if (!task)
		return;
	R_INT_ENA = 0;
	esp_intr_free(intr);
	vTaskDelete(task);
	intr = NULL;
	task = NULL;
}

int ble_transport_to_ll_cmd_impl(void *buf)
{
	const uint8_t *cmd = buf;
	uint8_t msg[2 + 3 + 255] = { TAG_BLE, H4_COMMAND };
	size_t len = 3 + cmd[2];
	/* No task: no emulator device, see ble_transport_ll_init. */
	int rc = task ? 0 : BLE_ERR_HW_FAIL;
	memcpy(msg + 2, cmd, len);
	if (rc == 0)
		send(msg, 2 + len);
	ble_transport_free(buf);
	return rc;
}

int ble_transport_to_ll_acl_impl(struct os_mbuf *om)
{
	uint8_t msg[PACKET_MAX] = { TAG_BLE, H4_ACL };
	uint16_t len = OS_MBUF_PKTLEN(om);
	int rc = BLE_ERR_INV_HCI_CMD_PARMS;
	if (len > 0 && len <= sizeof msg - 2) {
		rc = os_mbuf_copydata(om, 0, len, msg + 2);
		if (rc == 0)
			send(msg, 2 + len);
	}
	os_mbuf_free_chain(om);
	return rc;
}

/* Isochronous channels do not exist in the simulated controller. */
int ble_transport_to_ll_iso_impl(struct os_mbuf *om)
{
	os_mbuf_free_chain(om);
	return BLE_ERR_UNSUPPORTED;
}
