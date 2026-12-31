/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */
/*
 * Test host for the bridge core (emu#006 R4, bridge/tests/abi.rs): plain C
 * instead of QEMU. One device model with ABI number FIXTURE_ABI registers
 * like a QEMU model at realize; with the right number it toggles pin 2
 * every 1000 ps of its own virtual time.
 *
 * With FIXTURE_INPUT (emu#023) it also takes the engine inputs and prints
 * each as "in <now> <pin|EN|START> <level>".
 *
 * With FIXTURE_WIFI (emu#025) it prints each Wi-Fi message as
 * "wrx <now> <len> <first byte>" and sends it back with the first byte
 * plus 1.
 *
 * With FIXTURE_UART (emu#040) it is a UART model instead of the pin
 * toggle: UART1 routed to TX GPIO3 and GPIO46, RX GPIO46; at 1000 ps it
 * sends 'A' on UART1 and 'B' on UART0 (not routed); at 2000 ps it moves
 * UART1 to TX GPIO4, RX none and sends 'C'; at 3000 ps it routes UART1 TX
 * to no pin and sends 'D'. Received bytes print as "rx <now> <uart> <byte>".
 *
 * With FIXTURE_ADC (emu#047) it converts GPIO4 (ADC2 channel 0) every 1000 ps
 * and prints "adc <now> <microvolts>". With FIXTURE_ADC_PINS (emu#075) it
 * prints "pins <now> <mask>" instead.
 *
 * With FIXTURE_DAC (emu#074) the DAC on GPIO25 has 1650000 uV at 1000 ps and
 * is off at 2000 ps. With FIXTURE_TOUCH it prints "touched <now> <mask>"
 * every 1000 ps.
 */
#include "lohuwika_emu.h"
#include "lohuwika_emu_core.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#ifndef FIXTURE_ABI
#define FIXTURE_ABI LOHUWIKA_EMU_ABI
#endif

static const struct lohuwika_emu_model fixture = { FIXTURE_ABI, "fixture" };
static uint64_t now;
static uint64_t deadline = LOHUWIKA_EMU_NEVER;

static uint64_t host_now_ps(void *ctx)
{
	(void)ctx;
	return now;
}

static void host_arm(void *ctx, uint64_t ps)
{
	(void)ctx;
	deadline = ps;
}

static int host_read_line(void *ctx, char *buf, size_t size)
{
	(void)ctx;
	if (!fgets(buf, (int)size, stdin))
		return -1;
	buf[strcspn(buf, "\n")] = '\0';
	return 0;
}

static void host_write_line(void *ctx, const char *line)
{
	(void)ctx;
	printf("%s\n", line);
	fflush(stdout);
}

#ifdef FIXTURE_INPUT
static void fixture_input(void *opaque, unsigned pin, int level)
{
	(void)opaque;
	if (pin == LOHUWIKA_EMU_PIN_EN)
		printf("in %llu EN %d\n", (unsigned long long)now, level);
	else if (pin == LOHUWIKA_EMU_PIN_START)
		printf("in %llu START %d\n", (unsigned long long)now, level);
	else
		printf("in %llu %u %d\n", (unsigned long long)now, pin, level);
	fflush(stdout);
}
#endif

#ifdef FIXTURE_WIFI
static void fixture_wifi(void *opaque, const uint8_t *msg, size_t len)
{
	(void)opaque;
	static uint8_t back[LOHUWIKA_EMU_WIFI_MAX];
	printf("wrx %llu %zu %u\n", (unsigned long long)now, len, msg[0]);
	fflush(stdout);
	memcpy(back, msg, len);
	back[0]++;
	lohuwika_emu_wifi_tx(&fixture, back, len);
}
#endif

#ifdef FIXTURE_UART
static void fixture_rx(void *opaque, uint8_t byte)
{
	printf("rx %llu %u %u\n", (unsigned long long)now, *(const unsigned *)opaque, byte);
	fflush(stdout);
}

static void fixture_uart(unsigned step)
{
	if (step == 1) {
		lohuwika_emu_uart_tx(&fixture, 1, 'A', 10, "8N1");
		lohuwika_emu_uart_tx(&fixture, 0, 'B', 10, "8N1");
	} else if (step == 2) {
		lohuwika_emu_uart_route(&fixture, 1, 1ull << 4, -1);
		lohuwika_emu_uart_tx(&fixture, 1, 'C', 10, "8N1");
	} else if (step == 3) {
		lohuwika_emu_uart_route(&fixture, 1, 0, -1);
		lohuwika_emu_uart_tx(&fixture, 1, 'D', 10, "8N1");
	}
}
#endif

#ifdef FIXTURE_FIFO
static void fixture_moved(void *opaque)
{
	(void)opaque;
	printf("fifo %llu %u %d\n", (unsigned long long)now,
	       lohuwika_emu_uart_tx_waiting(&fixture, 0), lohuwika_emu_uart_tx_busy(&fixture, 0));
	fflush(stdout);
}
#endif

static void host_quit(void *ctx, int status)
{
	(void)ctx;
	fflush(stdout);
	exit(status);
}

int main(void)
{
	const struct lohuwika_emu_host host = {
		NULL, host_now_ps, host_arm, host_read_line, host_write_line, host_quit,
	};
	int level = 0;

	lohuwika_emu_core_init(&host);
	if (lohuwika_emu_register(&fixture) != 0)
		return 2; /* not reached: the core ends with EMU016 */
#ifdef FIXTURE_INPUT
	if (lohuwika_emu_input_handler(&fixture, fixture_input, NULL) != 0)
		return 3;
#endif
#ifdef FIXTURE_WIFI
	if (lohuwika_emu_wifi_rx_handler(&fixture, fixture_wifi, NULL) != 0)
		return 4;
#endif
#ifdef FIXTURE_UART
	static const unsigned uart1 = 1;
	lohuwika_emu_uart_rx_handler(&fixture, 1, fixture_rx, (void *)&uart1);
	lohuwika_emu_uart_route(&fixture, 1, (1ull << 3) | (1ull << 46), 46);
#endif
#ifdef FIXTURE_FIFO
	lohuwika_emu_uart_tx_handler(&fixture, 0, fixture_moved, NULL);
#endif
	lohuwika_emu_core_start();
	for (;;) {
		uint64_t edge = now - now % 1000 + 1000;
		if (deadline <= edge) {
			now = deadline;
			deadline = LOHUWIKA_EMU_NEVER;
			lohuwika_emu_core_timer();
		} else {
			now = edge;
#if defined(FIXTURE_FIFO)
			/* emu#052: at 1000 ps FIXTURE_FIFO bytes of 1000 ps each. */
			(void)level;
			if (now == 1000) {
				for (int i = 0; i < FIXTURE_FIFO; i++)
					lohuwika_emu_uart_tx(&fixture, 0, 'A', 100, "8N1");
				fixture_moved(NULL);
			}
#elif defined(FIXTURE_RESET)
			/* emu#054: at 1000 ps FIXTURE_RESET bytes ('A', 'B', ...; 1000 ps
			 * each), then the guest resets the chip. */
			(void)level;
			for (int i = 0; i < FIXTURE_RESET; i++)
				lohuwika_emu_uart_tx(&fixture, 0, (uint8_t)('A' + i), 100, "8N1");
			lohuwika_emu_core_reset();
			host_write_line(NULL, "reset");
			host_quit(NULL, 0);
#elif defined(FIXTURE_UART)
			(void)level;
			fixture_uart((unsigned)(now / 1000));
#elif defined(FIXTURE_ADC)
			(void)level;
			int64_t uv = 0;
			if (lohuwika_emu_sample(&fixture, 4, 2, 0, &uv) != 0)
				return 5;
			printf("adc %llu %lld\n", (unsigned long long)now, (long long)uv);
			fflush(stdout);
#elif defined(FIXTURE_ADC_PINS)
			(void)level;
			printf("pins %llu %llx\n", (unsigned long long)now,
			       (unsigned long long)lohuwika_emu_adc_pins(&fixture));
			fflush(stdout);
#elif defined(FIXTURE_DAC)
			(void)level;
			if (now <= 2000)
				lohuwika_emu_dac(&fixture, 25, now == 1000, 1650000);
#elif defined(FIXTURE_TOUCH)
			(void)level;
			printf("touched %llu %llx\n", (unsigned long long)now,
			       (unsigned long long)lohuwika_emu_touched(&fixture));
			fflush(stdout);
#elif defined(FIXTURE_FLASH)
			/* emu#050: one erase of sector 0x000000 per 1000 ps; at 3000 ps
			 * also 8 KiB from 0x001000 (sectors 0x001000 and 0x002000). */
			(void)level;
			lohuwika_emu_flash_erase(&fixture, 0, 4096);
			if (now == 3000)
				lohuwika_emu_flash_erase(&fixture, 0x1000, 8192);
#else
			level = !level;
			lohuwika_emu_pin(&fixture, 2, level);
#ifdef FIXTURE_POWER
			lohuwika_emu_power(&fixture, "cpu", level ? "active" : "idle",
					 level ? 80000000 : 0, level ? NULL : "waiti");
#endif
#ifdef FIXTURE_SLEEP
			/* emu#073: power and sleep at a light sleep and its wake-up. */
			lohuwika_emu_power(&fixture, "cpu", level ? "active" : "light_sleep",
					 level ? 80000000 : 0, NULL);
			lohuwika_emu_sleep(&fixture, level ? "active" : "light_sleep");
#endif
#endif
		}
	}
}
