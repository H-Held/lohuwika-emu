// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// spi_bytes (emu#098): 8 and 16 bit access to the SPI2 (GPSPI2) registers of
// the ESP32 and ESP32-S3. SCLK on GPIO4, MOSI on GPIO26 (ESP32) or GPIO38
// (ESP32-S3), mode 0, 1 MHz. The driver sends 0x0f first; this sets the bus
// up. Then, with the done interrupt masked:
//   W0 = 0x11223344, byte 0xa5 written at W0 + 1;
//   W1 = 0x11223344, half word 0xbeef written at W1 + 2.
// UART0 lines:
//   "bytes <W0> <byte at W0 + 1> <byte at W0 + 3> <W1> <half word at W1>
//    <half word at W1 + 2>"   (hex)
//   "sent <W0>"     after one byte (the LSB of W0) went out; the transfer is
//                   started by byte writes to SPI_CMD (UPDATE, then USR on
//                   the ESP32-S3; USR on the ESP32)
//   "timeout"       the transfer did not end within 10 ms
//   "err <step> <code>"

#include <stdint.h>
#include <stdio.h>
#include "driver/spi_master.h"
#include "esp_rom_sys.h"
#include "soc/spi_reg.h"

#define HOST 2
#define SCLK 4
#if CONFIG_IDF_TARGET_ESP32
#define MOSI 26
#else
#define MOSI 38
#endif

static volatile uint32_t *word(uint32_t addr)
{
	return (volatile uint32_t *)addr;
}

static volatile uint16_t *half(uint32_t addr)
{
	return (volatile uint16_t *)addr;
}

static volatile uint8_t *byte(uint32_t addr)
{
	return (volatile uint8_t *)addr;
}

void app_main(void)
{
	const spi_bus_config_t bus = {
		.sclk_io_num = SCLK,
		.mosi_io_num = MOSI,
		.miso_io_num = -1,
		.quadwp_io_num = -1,
		.quadhd_io_num = -1,
	};
	const spi_device_interface_config_t device = {
		.clock_speed_hz = 1000000,
		.mode = 0,
		.spics_io_num = -1,
		.queue_size = 1,
	};
	spi_device_handle_t handle;
	esp_err_t err = spi_bus_initialize(SPI2_HOST, &bus, SPI_DMA_DISABLED);
	if (err == ESP_OK)
		err = spi_bus_add_device(SPI2_HOST, &device, &handle);
	if (err != ESP_OK) {
		printf("err setup %d\n", err);
		return;
	}
	spi_transaction_t t = {
		.length = 8,
		.flags = SPI_TRANS_USE_TXDATA,
		.tx_data = { 0x0f },
	};
	err = spi_device_transmit(handle, &t);
	if (err != ESP_OK) {
		printf("err transmit %d\n", err);
		return;
	}
	// The register transfer below must not reach the driver's interrupt.
#if CONFIG_IDF_TARGET_ESP32
	*word(SPI_SLAVE_REG(HOST)) &= ~SPI_INT_EN_M;
#else
	*word(SPI_DMA_INT_ENA_REG(HOST)) &= ~SPI_TRANS_DONE_INT_ENA;
#endif
	*word(SPI_W0_REG(HOST)) = 0x11223344;
	*byte(SPI_W0_REG(HOST) + 1) = 0xa5;
	*word(SPI_W1_REG(HOST)) = 0x11223344;
	*half(SPI_W1_REG(HOST) + 2) = 0xbeef;
	printf("bytes %08lx %02x %02x %08lx %04x %04x\n", (unsigned long)*word(SPI_W0_REG(HOST)),
	       *byte(SPI_W0_REG(HOST) + 1), *byte(SPI_W0_REG(HOST) + 3),
	       (unsigned long)*word(SPI_W1_REG(HOST)), *half(SPI_W1_REG(HOST)),
	       *half(SPI_W1_REG(HOST) + 2));
	// USR is bit 18 (byte 2) on the ESP32, bit 24 (byte 3) on the ESP32-S3.
#if CONFIG_IDF_TARGET_ESP32
	*byte(SPI_CMD_REG(HOST) + 2) = SPI_USR >> 16;
#else
	*byte(SPI_CMD_REG(HOST) + 2) = SPI_UPDATE >> 16;
	*byte(SPI_CMD_REG(HOST) + 3) = SPI_USR >> 24;
#endif
	for (int us = 0; us < 10000; us += 10) {
		if (!(*word(SPI_CMD_REG(HOST)) & SPI_USR)) {
			printf("sent %08lx\n", (unsigned long)*word(SPI_W0_REG(HOST)));
			return;
		}
		esp_rom_delay_us(10);
	}
	printf("timeout\n");
}
