// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// lohuwika_validate: see include/lohuwika_validate.h.

#include <limits.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "esp_attr.h"
#include "esp_cpu.h"
#include "esp_event.h"
#include "esp_flash.h"
#include "esp_heap_caps.h"
#include "esp_log.h"
#include "esp_partition.h"
#include "esp_psram.h"
#include "esp_rom_sys.h"
#include "esp_system.h"
#include "esp_timer.h"
#include "esp_wifi.h"
#include "hal/uart_ll.h"
#include "lohuwika_mem.h"
#include "lohuwika_validate.h"
#include "nvs.h"
#include "nvs_flash.h"
#include "sdkconfig.h"

static void val(const char *key, long value)
{
	esp_rom_printf("VAL %s %d\n", key, (int)value);
}

static void done(const char *name)
{
	esp_rom_printf("VAL %s_done 1\n", name);
}

// ------------------------------------------------------------------ heap

/// Allocates `size` blocks with `caps` until NULL; frees them. Bytes got.
static long exhaust(size_t size, uint32_t caps, long *blocks)
{
	void **head = NULL;
	long bytes = 0;
	*blocks = 0;
	for (;;) {
		void **block = heap_caps_malloc(size, caps);
		if (!block)
			break;
		*block = head;
		head = block;
		bytes += (long)size;
		(*blocks)++;
	}
	while (head) {
		void **next = *head;
		heap_caps_free(head);
		head = next;
	}
	return bytes;
}

static void cmd_heap(void)
{
	const uint32_t internal = MALLOC_CAP_INTERNAL | MALLOC_CAP_8BIT;
	val("heap_internal_total", (long)heap_caps_get_total_size(internal));
	val("heap_internal_free", (long)heap_caps_get_free_size(internal));
	val("heap_internal_largest", (long)heap_caps_get_largest_free_block(internal));
	val("heap_internal_min", (long)heap_caps_get_minimum_free_size(internal));
	val("heap_spiram_total", (long)heap_caps_get_total_size(MALLOC_CAP_SPIRAM));
	val("heap_spiram_free", (long)heap_caps_get_free_size(MALLOC_CAP_SPIRAM));
	val("psram_size", esp_psram_is_initialized() ? (long)esp_psram_get_size() : 0);
	uint32_t size = 0;
	val("flash_size_err", esp_flash_get_size(NULL, &size));
	val("flash_size", (long)size);
	size = 0;
	val("flash_physical_err", esp_flash_get_physical_size(NULL, &size));
	val("flash_physical", (long)size);

	long blocks;
	long bytes = exhaust(1024, internal, &blocks);
	val("exhaust_internal_bytes", bytes);
	val("exhaust_internal_blocks", blocks);
	val("heap_internal_free_after", (long)heap_caps_get_free_size(internal));
	if (heap_caps_get_total_size(MALLOC_CAP_SPIRAM)) {
		bytes = exhaust(64 * 1024, MALLOC_CAP_SPIRAM, &blocks);
		val("exhaust_spiram_bytes", bytes);
	}
	void *huge = malloc(0x7FFFFFF0);
	val("malloc_huge_null", huge == NULL);
	free(huge);
	done("heap");
}

// ------------------------------------------------------------- NVS, wear

static esp_err_t nvs_init(void)
{
	esp_err_t err = nvs_flash_init();
	if (err == ESP_ERR_NVS_NO_FREE_PAGES || err == ESP_ERR_NVS_NEW_VERSION_FOUND) {
		nvs_flash_erase();
		err = nvs_flash_init();
	}
	return err;
}

static void cmd_nvs(long n)
{
	val("nvs_init", nvs_init());
	nvs_handle_t handle;
	val("nvs_open", nvs_open("validate", NVS_READWRITE, &handle));
	long fails = 0;
	int64_t t0 = esp_timer_get_time();
	for (long i = 0; i < n; i++) {
		if (nvs_set_u32(handle, "count", (uint32_t)i) != ESP_OK || nvs_commit(handle) != ESP_OK)
			fails++;
	}
	int64_t t1 = esp_timer_get_time();
	uint32_t last = 0;
	val("nvs_get", nvs_get_u32(handle, "count", &last));
	val("nvs_last", (long)last);
	val("nvs_fails", fails);
	val("nvs_writes", n);
	val("nvs_us", (long)(t1 - t0));
	nvs_stats_t stats;
	if (nvs_get_stats(NULL, &stats) == ESP_OK) {
		val("nvs_used_entries", (long)stats.used_entries);
		val("nvs_total_entries", (long)stats.total_entries);
	}
	nvs_close(handle);
	done("nvs");
}

static void cmd_wear(long n)
{
	const esp_partition_t *part =
		esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ESP_PARTITION_SUBTYPE_DATA_PHY, NULL);
	if (!part) {
		val("wear_partition", 0);
		done("wear");
		return;
	}
	long fails = 0, first_fail = -1;
	int64_t erase_us = 0;
	int64_t t0 = esp_timer_get_time();
	for (long i = 0; i < n; i++) {
		uint32_t data[4] = { (uint32_t)i, ~(uint32_t)i, 0x55AA55AAu, 0xA55AA55Au };
		uint32_t back[4] = { 0 };
		uint32_t erased = 0;
		int64_t e0 = esp_timer_get_time();
		esp_err_t err = esp_partition_erase_range(part, 0, part->erase_size);
		erase_us += esp_timer_get_time() - e0;
		if (err == ESP_OK)
			err = esp_partition_write(part, 0, data, sizeof data);
		if (err == ESP_OK)
			err = esp_partition_read(part, 0, back, sizeof back);
		if (err == ESP_OK)
			err = esp_partition_read(part, 64, &erased, sizeof erased);
		if (err != ESP_OK || memcmp(data, back, sizeof data) != 0 || erased != 0xFFFFFFFFu) {
			fails++;
			if (first_fail < 0)
				first_fail = i;
		}
	}
	int64_t t1 = esp_timer_get_time();
	val("wear_cycles", n);
	val("wear_fails", fails);
	val("wear_first_fail", first_fail);
	val("wear_us", (long)(t1 - t0));
	val("wear_erase_us_avg", n ? (long)(erase_us / n) : 0);
	done("wear");
}

// ------------------------------------------------------- ISR and serial

static volatile int ticks;
// isr_rom and isr_mark stop at this many calls (main polls only every tick).
static volatile int limit;

static void IRAM_ATTR isr_printf(void *arg)
{
	(void)arg;
	// Forbidden on a real chip: stdio takes a lock, not allowed in an ISR.
	printf("VAL isr_printf_line 1\n");
	ticks++;
}

static void IRAM_ATTR isr_rom(void *arg)
{
	(void)arg;
	if (ticks >= limit)
		return;
	esp_rom_printf("VAL isr_rom_line %d\n", ticks);
	ticks++;
}

static void IRAM_ATTR isr_mark(void *arg)
{
	(void)arg;
	if (ticks >= limit)
		return;
	esp_rom_printf("!");
	ticks++;
}

static esp_timer_handle_t isr_timer(esp_timer_cb_t callback)
{
	const esp_timer_create_args_t args = {
		.callback = callback,
		.dispatch_method = ESP_TIMER_ISR,
		.name = "validate",
	};
	esp_timer_handle_t timer;
	ESP_ERROR_CHECK(esp_timer_create(&args, &timer));
	return timer;
}

static void cmd_isr_printf(void)
{
	ticks = 0;
	esp_timer_handle_t timer = isr_timer(isr_printf);
	val("isr_printf_armed", 1);
	ESP_ERROR_CHECK(esp_timer_start_once(timer, 1000));
	vTaskDelay(pdMS_TO_TICKS(100));
	val("isr_printf_ticks", ticks);
	done("isr_printf");
}

static void cmd_isr_rom(long n)
{
	ticks = 0;
	limit = (int)n;
	esp_timer_handle_t timer = isr_timer(isr_rom);
	ESP_ERROR_CHECK(esp_timer_start_periodic(timer, 1000));
	while (ticks < n)
		vTaskDelay(1);
	esp_timer_stop(timer);
	esp_timer_delete(timer);
	val("isr_rom_ticks", ticks);
	done("isr_rom");
}

/// `n` bytes in lines of 50 ('c' x 49, '\n') with printf; time in us.
static long print_block(long n, char c)
{
	char line[51];
	memset(line, c, 49);
	line[49] = '\n';
	line[50] = 0;
	int64_t t0 = esp_timer_get_time();
	for (long left = n; left > 0; left -= 50) {
		if (left < 50) {
			line[left - 1] = '\n';
			line[left] = 0;
		}
		printf("%s", line);
	}
	fflush(stdout);
	return (long)(esp_timer_get_time() - t0);
}

static void cmd_flood(long n)
{
	long us = print_block(n, 'F');
	val("flood_bytes", n);
	val("flood_us", us);
	done("flood");
}

static void cmd_mixed(long n)
{
	ticks = 0;
	limit = (int)n;
	esp_timer_handle_t timer = isr_timer(isr_mark);
	ESP_ERROR_CHECK(esp_timer_start_periodic(timer, 1000));
	while (ticks < 1)
		;
	long us = print_block(600, 'M');
	while (ticks < n)
		vTaskDelay(1);
	esp_timer_stop(timer);
	esp_timer_delete(timer);
	esp_rom_printf("\n");
	val("mixed_main_us", us);
	val("mixed_ticks", ticks);
	done("mixed");
}

// --------------------------------------------------------------- compute

static void cmd_compute(void)
{
	volatile int32_t i32 = INT32_MAX;
	volatile uint32_t u32 = UINT32_MAX;
	// Two's complement wrap; written through uint32_t (signed overflow is UB).
	val("i32_wrap", (int32_t)((uint32_t)i32 + 1u));
	val("u32_wrap", (long)(uint32_t)(u32 + 1u));
	volatile float f = 16777217.0f;
	val("f32_16777217", (long)f);
	volatile float zero = 0.0f;
	val("fdiv0_inf", isinf(1.0f / zero) ? 1 : 0);

	const int n = 20000;
	volatile float xf = 1.0f;
	uint32_t c0 = esp_cpu_get_cycle_count();
	int64_t t0 = esp_timer_get_time();
	for (int i = 0; i < n; i++)
		xf = xf * 1.000001f + 0.5f;
	uint32_t c1 = esp_cpu_get_cycle_count();
	int64_t t1 = esp_timer_get_time();
	volatile double xd = 1.0;
	for (int i = 0; i < n; i++)
		xd = xd * 1.000001 + 0.5;
	uint32_t c2 = esp_cpu_get_cycle_count();
	int64_t t2 = esp_timer_get_time();
	val("float_ops", n);
	val("float_cycles", (long)(c1 - c0));
	val("float_us", (long)(t1 - t0));
	val("double_cycles", (long)(c2 - c1));
	val("double_us", (long)(t2 - t1));

	// Cycle counter against esp_timer over 10 ms.
	c0 = esp_cpu_get_cycle_count();
	t0 = esp_timer_get_time();
	while (esp_timer_get_time() - t0 < 10000)
		;
	c1 = esp_cpu_get_cycle_count();
	t1 = esp_timer_get_time();
	val("ccount_10ms", (long)(c1 - c0));
	val("ccount_10ms_us", (long)(t1 - t0));

	// 2 instructions per pass (addi, taken bnez).
	uint32_t passes = 100000;
	c0 = esp_cpu_get_cycle_count();
	t0 = esp_timer_get_time();
	__asm__ volatile("1: addi %0, %0, -1\n\tbnez %0, 1b\n" : "+r"(passes));
	c1 = esp_cpu_get_cycle_count();
	t1 = esp_timer_get_time();
	val("loop_passes", 100000);
	val("loop_cycles", (long)(c1 - c0));
	val("loop_us", (long)(t1 - t0));
	done("compute");
}

static void cmd_div0(void)
{
	volatile int a = 1, b = 0;
	val("div0_start", 1);
	int c = a / b;
	val("div0_result", c);
	done("div0");
}

// ------------------------------------------------------------------ Wi-Fi

static void cmd_wifi(void)
{
	val("wifi_nvs", nvs_init());
	val("wifi_event_loop", esp_event_loop_create_default());
	wifi_init_config_t config = WIFI_INIT_CONFIG_DEFAULT();
	esp_err_t err = esp_wifi_init(&config);
	val("wifi_init", err);
	if (err == ESP_OK) {
		val("wifi_mode", esp_wifi_set_mode(WIFI_MODE_STA));
		val("wifi_start", esp_wifi_start());
	}
	done("wifi");
}

// ------------------------------------------------------------- commands

/// One line from UART0 RX (polled), without the line end.
static void read_line(char *buf, size_t size)
{
	size_t len = 0;
	for (;;) {
		uint8_t c;
		uart_dev_t *uart = UART_LL_GET_HW(0);
		if (uart_ll_get_rxfifo_len(uart) == 0) {
			vTaskDelay(1);
			continue;
		}
		uart_ll_read_rxfifo(uart, &c, 1);
		if (c == '\n' || c == '\r') {
			if (len) {
				buf[len] = 0;
				return;
			}
			continue;
		}
		if (len < size - 1)
			buf[len++] = (char)c;
	}
}

void lohuwika_validate_run(void)
{
	int64_t us = esp_timer_get_time();
	uint32_t ccount = esp_cpu_get_cycle_count();
	lohuwika_mem_start();
	esp_log_level_set("*", ESP_LOG_WARN);
	esp_rom_printf("VAL chip %s\n", CONFIG_IDF_TARGET);
	val("reset_reason", esp_reset_reason());
	val("app_main_us", (long)us);
	val("app_main_ccount", (long)ccount);
	val("cpu_ticks_per_us", (long)esp_rom_get_cpu_ticks_per_us());
	val("ready", 1);
	for (;;) {
		char line[32];
		read_line(line, sizeof line);
		char *arg = strchr(line, ' ');
		long n = 0;
		if (arg) {
			*arg++ = 0;
			n = strtol(arg, NULL, 10);
		}
		if (!strcmp(line, "heap"))
			cmd_heap();
		else if (!strcmp(line, "nvs"))
			cmd_nvs(n);
		else if (!strcmp(line, "wear"))
			cmd_wear(n);
		else if (!strcmp(line, "isr_printf"))
			cmd_isr_printf();
		else if (!strcmp(line, "isr_rom"))
			cmd_isr_rom(n);
		else if (!strcmp(line, "flood"))
			cmd_flood(n);
		else if (!strcmp(line, "mixed"))
			cmd_mixed(n);
		else if (!strcmp(line, "compute"))
			cmd_compute();
		else if (!strcmp(line, "div0"))
			cmd_div0();
		else if (!strcmp(line, "wifi"))
			cmd_wifi();
		else
			esp_rom_printf("VAL unknown_command 1\n");
	}
}
