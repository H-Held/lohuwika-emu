// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// demo (emu#020 R1): firmware of the product example.
// - GPIO2 toggles every 1 ms (periodic esp_timer, ISR dispatch, as `blink`).
// - UART0 (TX GPIO43), 115200 baud 8N1: "tick <n>\r\n" every 10 ms, n from 0.
//   Tick n goes out with the timer call 10 n + 1, so tick 0 comes with the
//   first GPIO2 edge.
// - GPIO4 input: each rising edge sends "btn\r\n".
//
// The ISRs only set notification bits; the main task writes the lines.

#include <stdio.h>

#include "driver/gpio.h"
#include "driver/uart.h"
#include "esp_timer.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"

#define BIT_TICK 1u
#define BIT_BTN 2u

static TaskHandle_t main_task;
static int level;
static unsigned calls;

static void notify_from_isr(uint32_t bit)
{
	BaseType_t woken = pdFALSE;
	xTaskNotifyFromISR(main_task, bit, eSetBits, &woken);
	portYIELD_FROM_ISR(woken);
}

static void toggle(void *arg)
{
	(void)arg;
	level = !level;
	gpio_set_level(GPIO_NUM_2, level);
	if (calls++ % 10 == 0)
		notify_from_isr(BIT_TICK);
}

static void button(void *arg)
{
	(void)arg;
	notify_from_isr(BIT_BTN);
}

static void send(const char *text, int length)
{
	uart_write_bytes(UART_NUM_0, text, length);
}

void app_main(void)
{
	main_task = xTaskGetCurrentTaskHandle();

	const uart_config_t uart = {
		.baud_rate = 115200,
		.data_bits = UART_DATA_8_BITS,
		.parity = UART_PARITY_DISABLE,
		.stop_bits = UART_STOP_BITS_1,
		.flow_ctrl = UART_HW_FLOWCTRL_DISABLE,
		.source_clk = UART_SCLK_APB,
	};
	ESP_ERROR_CHECK(uart_driver_install(UART_NUM_0, 256, 256, 0, NULL, 0));
	ESP_ERROR_CHECK(uart_param_config(UART_NUM_0, &uart));

	gpio_reset_pin(GPIO_NUM_2);
	gpio_set_direction(GPIO_NUM_2, GPIO_MODE_OUTPUT);
	gpio_set_level(GPIO_NUM_2, 0);

	const gpio_config_t input = {
		.pin_bit_mask = 1ull << GPIO_NUM_4,
		.mode = GPIO_MODE_INPUT,
		.pull_up_en = GPIO_PULLUP_DISABLE,
		.pull_down_en = GPIO_PULLDOWN_DISABLE,
		.intr_type = GPIO_INTR_POSEDGE,
	};
	ESP_ERROR_CHECK(gpio_config(&input));
	ESP_ERROR_CHECK(gpio_install_isr_service(0));
	ESP_ERROR_CHECK(gpio_isr_handler_add(GPIO_NUM_4, button, NULL));

	const esp_timer_create_args_t args = {
		.callback = toggle,
		.dispatch_method = ESP_TIMER_ISR,
		.name = "demo",
	};
	esp_timer_handle_t timer;
	ESP_ERROR_CHECK(esp_timer_create(&args, &timer));
	// Start at the next whole millisecond, as `blink`.
	int64_t start = (esp_timer_get_time() / 1000 + 1) * 1000;
	while (esp_timer_get_time() < start)
		;
	ESP_ERROR_CHECK(esp_timer_start_periodic(timer, 1000));

	unsigned tick = 0;
	for (;;) {
		uint32_t bits = 0;
		xTaskNotifyWait(0, UINT32_MAX, &bits, portMAX_DELAY);
		if (bits & BIT_TICK) {
			char line[24];
			int length = snprintf(line, sizeof line, "tick %u\r\n", tick++);
			send(line, length);
		}
		if (bits & BIT_BTN)
			send("btn\r\n", 5);
	}
}
