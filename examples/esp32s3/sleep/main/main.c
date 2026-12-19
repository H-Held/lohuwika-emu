// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// sleep (emu#063): two light sleeps of 50 ms with timer wake-up (ESP-IDF
// measures its wake-up time in the first one), light sleep until
// GPIO4 is high, deep sleep 100 ms with timer wake-up. After the deep sleep
// the chip boots again; a variable in RTC memory counts the boots. GPIO5 high
// at the first boot: deep sleep without a wake-up source instead. Every line
// on UART0 has the wake-up cause (4: timer, 7: GPIO) and the slept time of
// esp_timer in us.

#include "driver/gpio.h"
#include "esp_attr.h"
#include "esp_rom_sys.h"
#include "esp_sleep.h"
#include "esp_timer.h"

static RTC_DATA_ATTR unsigned boots;

static void light_sleep(const char *name)
{
	const int64_t start = esp_timer_get_time();
	const esp_err_t err = esp_light_sleep_start();
	const int64_t slept = esp_timer_get_time() - start;
	esp_rom_printf("%s err=%d cause=%d us=%u\n", name, err, esp_sleep_get_wakeup_cause(), (unsigned)slept);
}

void app_main(void)
{
	boots++;
	esp_rom_printf("boot %u cause=%d\n", boots, esp_sleep_get_wakeup_cause());
	if (boots > 1)
		return;

	gpio_set_direction(GPIO_NUM_4, GPIO_MODE_INPUT);
	gpio_set_direction(GPIO_NUM_5, GPIO_MODE_INPUT);
	if (gpio_get_level(GPIO_NUM_5)) {
		esp_rom_printf("no wake-up source\n");
		esp_deep_sleep_start();
	}

	esp_sleep_enable_timer_wakeup(50 * 1000);
	light_sleep("timer");
	light_sleep("again");

	esp_sleep_disable_wakeup_source(ESP_SLEEP_WAKEUP_TIMER);
	gpio_wakeup_enable(GPIO_NUM_4, GPIO_INTR_HIGH_LEVEL);
	esp_sleep_enable_gpio_wakeup();
	light_sleep("gpio");

	esp_sleep_disable_wakeup_source(ESP_SLEEP_WAKEUP_GPIO);
	esp_sleep_enable_timer_wakeup(100 * 1000);
	esp_rom_printf("deep\n");
	esp_deep_sleep_start();
}
