/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * lohuwika-wifi (emu#025): mailbox between the firmware's esp_wifi shim and
 * lohuwika-emu. Registers (32 bit, little endian):
 *
 *   0x00 ID       R  0x4d535746 ("MSWF")
 *   0x04 VERSION  R  1
 *   0x08 STATUS   R  bit 0: a message waits (RX_LEN > 0)
 *   0x0c INT_ENA  RW bit 0: interrupt while a message waits (level)
 *   0x20 TX_LEN   W  start a message of n bytes (1..1600)
 *   0x24 TX_DATA  W  next 4 bytes of the message
 *   0x28 TX_GO    W  send the message to lohuwika-emu
 *   0x30 RX_LEN   R  bytes of the oldest waiting message, 0: none
 *   0x34 RX_DATA  R  next 4 bytes of it
 *   0x38 RX_POP   W  drop it
 *   0x3c RX_DROP  R  messages dropped because the queue was full
 *
 * Mapped at 0x3ff73000 (ESP32) or 0x60033000 (ESP32-S3), the Wi-Fi MAC
 * area of the chips (unused without the Wi-Fi blob), interrupt source 0
 * (ETS_WIFI_MAC_INTR_SOURCE).
 *
 * A second mailbox with the same registers 0x100 above it carries HCI packets
 * of Bluetooth LE (emu#027), interrupt source ETS_BT_MAC_INTR_SOURCE.
 * Messages to the firmware whose first byte is LOHUWIKA_WIFI_BLE go there, all
 * others to the first one.
 */

#ifndef LOHUWIKA_WIFI_H
#define LOHUWIKA_WIFI_H

#define TYPE_LOHUWIKA_WIFI "lohuwika-wifi"
#define LOHUWIKA_WIFI_ID 0x4d535746u
#define LOHUWIKA_WIFI_BLE 0xb0u
#define LOHUWIKA_WIFI_BASE_ESP32 0x3ff73000u
#define LOHUWIKA_WIFI_BASE_ESP32S3 0x60033000u

/* Creates both mailboxes for the current machine (esp32 or esp32s3), maps
 * them and connects their interrupts. Call after the machine is built. 0: done;
 * -1: machine without an interrupt matrix of these chips. */
int lohuwika_wifi_attach(void);

#endif
