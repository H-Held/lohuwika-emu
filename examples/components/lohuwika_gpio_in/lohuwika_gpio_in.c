// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// lohuwika_gpio_in: see include/lohuwika_gpio_in.h.

#include <stdint.h>

#include "driver/gpio.h"
#include "esp_rom_sys.h"
#include "freertos/FreeRTOS.h"
#include "freertos/queue.h"
#include "lohuwika_gpio_in.h"
#include "sdkconfig.h"

#if CONFIG_IDF_TARGET_ESP32
static const gpio_num_t pins[] = { 4, 5, 18, 19, 36, 21 };
#else
static const gpio_num_t pins[] = { 4, 5, 6, 7, 40, 8 };
#endif
static const gpio_int_type_t types[] = {
	GPIO_INTR_POSEDGE, GPIO_INTR_NEGEDGE, GPIO_INTR_ANYEDGE,
	GPIO_INTR_HIGH_LEVEL, GPIO_INTR_POSEDGE, GPIO_INTR_DISABLE,
};
#define PINS (sizeof pins / sizeof pins[0])

struct event {
	uint8_t pin;
	uint8_t level;
};

static QueueHandle_t queue;

static void isr(void *arg)
{
	gpio_num_t pin = (gpio_num_t)(intptr_t)arg;
	struct event e = { .pin = (uint8_t)pin, .level = (uint8_t)gpio_get_level(pin) };
	if (pin == pins[3])
		gpio_intr_disable(pin);
	BaseType_t woken = pdFALSE;
	xQueueSendFromISR(queue, &e, &woken);
	portYIELD_FROM_ISR(woken);
}

void lohuwika_gpio_in_run(void)
{
	queue = xQueueCreate(32, sizeof(struct event));
	ESP_ERROR_CHECK(gpio_install_isr_service(0));
	for (unsigned i = 0; i < PINS; i++) {
		const gpio_config_t config = {
			.pin_bit_mask = 1ull << pins[i],
			.mode = GPIO_MODE_INPUT,
			.pull_up_en = GPIO_PULLUP_DISABLE,
			.pull_down_en = GPIO_PULLDOWN_DISABLE,
			.intr_type = types[i],
		};
		ESP_ERROR_CHECK(gpio_config(&config));
		if (types[i] != GPIO_INTR_DISABLE)
			ESP_ERROR_CHECK(gpio_isr_handler_add(pins[i], isr, (void *)(intptr_t)pins[i]));
	}
	esp_rom_printf("gpio_in ready\n");
	for (;;) {
		struct event e;
		if (xQueueReceive(queue, &e, portMAX_DELAY) != pdTRUE)
			continue;
		unsigned mask = 0;
		for (unsigned i = 0; i < PINS; i++)
			mask |= (unsigned)gpio_get_level(pins[i]) << i;
		esp_rom_printf("irq %u %u %02x\n", e.pin, e.level, mask);
	}
}
