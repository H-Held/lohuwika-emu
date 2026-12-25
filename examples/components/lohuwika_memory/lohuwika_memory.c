// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// lohuwika_memory: see include/lohuwika_memory.h.

#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "esp_flash.h"
#include "esp_flash_chips/esp_flash_types.h"
#include "esp_heap_caps.h"
#include "esp_partition.h"
#include "esp_rom_sys.h"
#include "hal/uart_ll.h"
#include "lohuwika_memory.h"
#include "nvs.h"
#include "nvs_flash.h"
#include "sdkconfig.h"

#define SECTOR 4096u
#define BIG_BYTES 6000
#define FILL_BYTES 64
#define RAND_KEYS 16
// Subtype of the data partition "memtest" (partitions.csv of the projects).
#define MEMTEST_SUBTYPE 0x40

static void val(const char *key, long value)
{
	esp_rom_printf("VAL %s %d\n", key, (int)value);
}

static void val2(const char *head, const char *key, long value)
{
	esp_rom_printf("VAL %s_%s %d\n", head, key, (int)value);
}

static void done(const char *name)
{
	esp_rom_printf("VAL %s_done 1\n", name);
}

static uint32_t fnv(uint32_t hash, const void *data, size_t len)
{
	const uint8_t *bytes = data;
	for (size_t i = 0; i < len; i++) {
		hash ^= bytes[i];
		hash *= 16777619u;
	}
	return hash;
}

#define FNV_START 2166136261u

// ---------------------------------------------------------------- limits

static void caps_limit(const char *name, uint32_t caps)
{
	size_t total = heap_caps_get_total_size(caps);
	size_t largest = heap_caps_get_largest_free_block(caps);
	val2(name, "total", (long)total);
	val2(name, "free", (long)heap_caps_get_free_size(caps));
	val2(name, "largest", (long)largest);
	void *block = largest ? heap_caps_malloc(largest, caps) : NULL;
	val2(name, "largest_ok", block != NULL);
	heap_caps_free(block);
	void *over = heap_caps_malloc(total + 1, caps);
	val2(name, "over_null", over == NULL);
	heap_caps_free(over);
}

#define MAX_PIECES 64

/// Takes all memory of `caps` in largest-block pieces, writes the pattern at
/// the first and last byte of each, then reads all back.
static void caps_pattern(const char *name, uint32_t caps)
{
	uint8_t *pieces[MAX_PIECES];
	size_t sizes[MAX_PIECES];
	int n = 0;
	long bytes = 0;
	while (n < MAX_PIECES) {
		size_t size = heap_caps_get_largest_free_block(caps);
		if (size < 16)
			break;
		uint8_t *piece = heap_caps_malloc(size, caps);
		if (!piece)
			break;
		piece[0] = lohuwika_memory_pattern((uint32_t)(uintptr_t)piece);
		piece[size - 1] = lohuwika_memory_pattern((uint32_t)(uintptr_t)(piece + size - 1));
		pieces[n] = piece;
		sizes[n] = size;
		bytes += (long)size;
		n++;
	}
	for (int i = 0; i < n; i++) {
		uint8_t *last = pieces[i] + sizes[i] - 1;
		esp_rom_printf("MEM %s %08x %02x\n", name, (unsigned)(uintptr_t)pieces[i], pieces[i][0]);
		esp_rom_printf("MEM %s %08x %02x\n", name, (unsigned)(uintptr_t)last, *last);
	}
	for (int i = 0; i < n; i++)
		heap_caps_free(pieces[i]);
	val2(name, "pieces", n);
	val2(name, "bytes", bytes);
}

/// Erases the sector of `addr`, writes the pattern byte at `addr`, reads it
/// back.
static esp_err_t flash_byte(const char *name, uint32_t addr)
{
	uint8_t byte = lohuwika_memory_pattern(addr);
	uint8_t back = 0;
	esp_err_t err = esp_flash_erase_region(NULL, addr & ~(SECTOR - 1), SECTOR);
	if (err == ESP_OK)
		err = esp_flash_write(NULL, &byte, addr, 1);
	if (err == ESP_OK)
		err = esp_flash_read(NULL, &back, addr, 1);
	if (err == ESP_OK)
		esp_rom_printf("MEM %s %08x %02x\n", name, (unsigned)addr, back);
	return err;
}

static void flash_pattern(void)
{
	const esp_partition_t *part =
		esp_partition_find_first(ESP_PARTITION_TYPE_DATA, MEMTEST_SUBTYPE, "memtest");
	val("flash_partition", part != NULL);
	if (part) {
		val("flash_partition_offset", (long)part->address);
		val("flash_partition_size", (long)part->size);
		val("flash_first_err", flash_byte("flash", part->address));
		val("flash_last_err", flash_byte("flash", part->address + part->size - 1));
	}
	uint32_t header = esp_flash_default_chip->size;
	uint32_t physical = 0;
	val("flash_physical_err", esp_flash_get_physical_size(NULL, &physical));
	val("flash_size", (long)header);
	val("flash_physical", (long)physical);
	// The API refuses addresses past the size of the image header; the
	// chip itself has `physical` bytes.
	if (physical) {
		esp_flash_default_chip->size = physical;
		val("flash_end_err", flash_byte("flash_end", physical - 1));
		esp_flash_default_chip->size = header;
	}
}

static void cmd_limits(void)
{
	const uint32_t internal = MALLOC_CAP_INTERNAL | MALLOC_CAP_8BIT;
	caps_limit("internal", internal);
	caps_limit("spiram", MALLOC_CAP_SPIRAM);
	caps_pattern("internal", internal);
	if (heap_caps_get_total_size(MALLOC_CAP_SPIRAM))
		caps_pattern("psram", MALLOC_CAP_SPIRAM);
	flash_pattern();
	done("limits");
}

// ------------------------------------------------------------------- NVS

static bool nvs_ready;

static esp_err_t nvs_start(nvs_handle_t *handle)
{
	if (!nvs_ready) {
		esp_err_t err = nvs_flash_init();
		val("nvs_init", err);
		if (err != ESP_OK)
			return err;
		nvs_ready = true;
		nvs_stats_t stats;
		if (nvs_get_stats(NULL, &stats) == ESP_OK)
			val("nvs_total_entries", (long)stats.total_entries);
		const esp_partition_t *part = esp_partition_find_first(
			ESP_PARTITION_TYPE_DATA, ESP_PARTITION_SUBTYPE_DATA_NVS, NULL);
		val("nvs_partition_size", part ? (long)part->size : 0);
	}
	esp_err_t err = nvs_open("memory", NVS_READWRITE, handle);
	val("nvs_open", err);
	return err;
}

static void nvs_used(void)
{
	nvs_stats_t stats;
	if (nvs_get_stats(NULL, &stats) == ESP_OK)
		val("nvs_used_entries", (long)stats.used_entries);
}

static uint8_t blob_byte(long key, long j)
{
	return (uint8_t)(key * 7 + j * 13 + 1);
}

static void blob_fill(uint8_t *buf, size_t len, long key)
{
	for (size_t j = 0; j < len; j++)
		buf[j] = blob_byte(key, (long)j);
}

static void cmd_nvs_erase(void)
{
	if (nvs_ready)
		nvs_flash_deinit();
	nvs_ready = false;
	val("nvs_erase", nvs_flash_erase());
	done("nvs_erase");
}

static void cmd_nvs_put(void)
{
	nvs_handle_t handle;
	if (nvs_start(&handle) == ESP_OK) {
		static uint8_t big[BIG_BYTES];
		blob_fill(big, sizeof big, 1);
		val("put_word", nvs_set_u32(handle, "word", 0x080C0FFEu));
		val("put_big", nvs_set_blob(handle, "big", big, sizeof big));
		val("put_commit", nvs_commit(handle));
		val("put_big_digest", (long)fnv(FNV_START, big, sizeof big));
		nvs_used();
		nvs_close(handle);
	}
	done("nvs_put");
}

static void cmd_nvs_get(void)
{
	nvs_handle_t handle;
	if (nvs_start(&handle) == ESP_OK) {
		uint32_t word = 0;
		esp_err_t err = nvs_get_u32(handle, "word", &word);
		val("get_word_err", err);
		if (err == ESP_OK)
			val("get_word", (long)word);
		static uint8_t big[BIG_BYTES];
		size_t len = sizeof big;
		err = nvs_get_blob(handle, "big", big, &len);
		val("get_big_err", err);
		if (err == ESP_OK) {
			val("get_big_len", (long)len);
			val("get_big_digest", (long)fnv(FNV_START, big, len));
		}
		nvs_close(handle);
	}
	done("nvs_get");
}

/// Reads "f0" to "f<n-1>": wrong or missing blobs, digest; then "f<n>".
static void fill_check(nvs_handle_t handle, long n, const char *head)
{
	uint32_t digest = FNV_START;
	long bad = 0;
	for (long i = 0; i < n; i++) {
		char key[16];
		uint8_t want[FILL_BYTES], got[FILL_BYTES];
		size_t len = sizeof got;
		snprintf(key, sizeof key, "f%ld", i);
		blob_fill(want, sizeof want, i + 2);
		if (nvs_get_blob(handle, key, got, &len) != ESP_OK || len != sizeof got
		    || memcmp(want, got, sizeof got) != 0) {
			bad++;
			continue;
		}
		digest = fnv(digest, got, len);
	}
	char key[16];
	uint8_t got[FILL_BYTES];
	size_t len = sizeof got;
	snprintf(key, sizeof key, "f%ld", n);
	val2(head, "bad", bad);
	val2(head, "digest", (long)digest);
	val2(head, "next_err", nvs_get_blob(handle, key, got, &len));
}

static void cmd_nvs_fill(void)
{
	nvs_handle_t handle;
	if (nvs_start(&handle) == ESP_OK) {
		long n = 0;
		esp_err_t err = ESP_OK;
		for (;;) {
			char key[16];
			uint8_t blob[FILL_BYTES];
			snprintf(key, sizeof key, "f%ld", n);
			blob_fill(blob, sizeof blob, n + 2);
			err = nvs_set_blob(handle, key, blob, sizeof blob);
			if (err == ESP_OK)
				err = nvs_commit(handle);
			if (err != ESP_OK)
				break;
			n++;
		}
		val("fill_count", n);
		val("fill_err", err);
		nvs_used();
		fill_check(handle, n, "fill");
		nvs_close(handle);
	}
	done("nvs_fill");
}

static void cmd_nvs_check(long n)
{
	nvs_handle_t handle;
	if (nvs_start(&handle) == ESP_OK) {
		fill_check(handle, n, "check");
		nvs_close(handle);
	}
	done("nvs_check");
}

// ------------------------------------------------------------ random NVS

static uint32_t rng;

static uint32_t next(void)
{
	rng ^= rng << 13;
	rng ^= rng >> 17;
	rng ^= rng << 5;
	return rng;
}

/// Digest of one result: kind, key, value (little endian).
static uint32_t fold(uint32_t digest, uint8_t kind, uint8_t key, uint32_t value)
{
	uint8_t bytes[6] = { kind, key, (uint8_t)value, (uint8_t)(value >> 8),
			     (uint8_t)(value >> 16), (uint8_t)(value >> 24) };
	return fnv(digest, bytes, sizeof bytes);
}

/// Result kinds: 1 set, 2 get found, 3 get not found, 4 erased, 5 erase
/// not found.
static uint32_t rand_get(nvs_handle_t handle, uint32_t digest, uint8_t key, long *errors)
{
	char name[8];
	uint32_t value = 0;
	snprintf(name, sizeof name, "r%u", key);
	esp_err_t err = nvs_get_u32(handle, name, &value);
	if (err == ESP_OK)
		return fold(digest, 2, key, value);
	if (err == ESP_ERR_NVS_NOT_FOUND)
		return fold(digest, 3, key, 0);
	(*errors)++;
	return digest;
}

static void cmd_rand(long seed, long n)
{
	nvs_handle_t handle;
	if (nvs_start(&handle) == ESP_OK) {
		rng = seed ? (uint32_t)seed : 1;
		uint32_t digest = FNV_START;
		long errors = 0, sets = 0, gets = 0, erases = 0;
		for (long i = 0; i < n; i++) {
			uint32_t r = next();
			uint8_t key = r % RAND_KEYS;
			uint32_t kind = (r >> 8) % 4;
			char name[8];
			snprintf(name, sizeof name, "r%u", key);
			if (kind <= 1) {
				uint32_t value = next();
				if (nvs_set_u32(handle, name, value) != ESP_OK
				    || nvs_commit(handle) != ESP_OK)
					errors++;
				digest = fold(digest, 1, key, value);
				sets++;
			} else if (kind == 2) {
				digest = rand_get(handle, digest, key, &errors);
				gets++;
			} else {
				esp_err_t err = nvs_erase_key(handle, name);
				if (err == ESP_OK)
					err = nvs_commit(handle);
				if (err == ESP_OK)
					digest = fold(digest, 4, key, 0);
				else if (err == ESP_ERR_NVS_NOT_FOUND)
					digest = fold(digest, 5, key, 0);
				else
					errors++;
				erases++;
			}
		}
		val("rand_seed", seed);
		val("rand_ops", n);
		val("rand_sets", sets);
		val("rand_gets", gets);
		val("rand_erases", erases);
		val("rand_errors", errors);
		val("rand_digest", (long)digest);
		nvs_close(handle);
	}
	done("rand");
}

static void cmd_rand_dump(void)
{
	nvs_handle_t handle;
	if (nvs_start(&handle) == ESP_OK) {
		uint32_t digest = FNV_START;
		long errors = 0;
		for (uint8_t key = 0; key < RAND_KEYS; key++)
			digest = rand_get(handle, digest, key, &errors);
		val("dump_errors", errors);
		val("dump_digest", (long)digest);
		nvs_close(handle);
	}
	done("rand_dump");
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

void lohuwika_memory_run(void)
{
	esp_rom_printf("VAL chip %s\n", CONFIG_IDF_TARGET);
	val("ready", 1);
	for (;;) {
		char line[48];
		read_line(line, sizeof line);
		long n = 0, m = 0;
		char *arg = strchr(line, ' ');
		if (arg) {
			*arg++ = 0;
			char *end;
			n = strtol(arg, &end, 10);
			m = strtol(end, NULL, 10);
		}
		if (!strcmp(line, "limits"))
			cmd_limits();
		else if (!strcmp(line, "nvs_erase"))
			cmd_nvs_erase();
		else if (!strcmp(line, "nvs_put"))
			cmd_nvs_put();
		else if (!strcmp(line, "nvs_get"))
			cmd_nvs_get();
		else if (!strcmp(line, "nvs_fill"))
			cmd_nvs_fill();
		else if (!strcmp(line, "nvs_check"))
			cmd_nvs_check(n);
		else if (!strcmp(line, "rand"))
			cmd_rand(n, m);
		else if (!strcmp(line, "rand_dump"))
			cmd_rand_dump();
		else
			esp_rom_printf("VAL unknown_command 1\n");
	}
}
