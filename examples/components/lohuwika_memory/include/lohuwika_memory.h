// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// lohuwika_memory (emu#080): memory limits and NVS retention, one source
// for ESP32 and ESP32-S3. Host test: cli/tests/esp32/memory_matrix.rs. Doc:
// docs/esp32-memory-matrix.md.
//
// Output on UART0 (esp_rom_printf), one value per line:
//
//   VAL <key> <int>               values; codes are esp_err_t
//   MEM <region> <addr> <byte>    byte read back at addr (both hex)
//
// The byte written at address a is lohuwika_memory_pattern(a): the host
// computes it again. After boot: "VAL chip <target>", "VAL ready 1". Then
// one command per line on UART0 RX ("<name>[ <n>[ <m>]]\n"); each ends with
// "VAL <name>_done 1":
//
//   limits          per capability (internal: MALLOC_CAP_INTERNAL |
//                   MALLOC_CAP_8BIT, spiram: MALLOC_CAP_SPIRAM) total,
//                   free, largest free block, malloc(largest) works,
//                   malloc(total + 1) is NULL; then all of it taken in
//                   largest-block pieces, the pattern written at the first
//                   and last byte of each piece and read back (MEM
//                   internal, MEM psram); the first and last byte of the
//                   data partition "memtest" (MEM flash) and the last byte
//                   of the physical flash chip (MEM flash_end)
//   nvs_erase       nvs_flash_erase()
//   nvs_put         u32 "word" and a 6000 byte blob "big" (more than one
//                   4 KiB page: crosses a sector), committed
//   nvs_get         reads "word" and "big" back
//   nvs_fill        64 byte blobs "f<i>" until a write fails; then reads
//                   them all back and the failed key
//   nvs_check <n>   reads "f0" to "f<n-1>" back and "f<n>"
//   rand <seed> <n> n random set/get/erase operations on 16 u32 keys
//                   "r0" to "r15" (xorshift32, digest of every result)
//   rand_dump       reads "r0" to "r15" (digest of the results)
//
// Digest: FNV-1a 32 over the bytes; printed as signed int.

#pragma once

#include <stdint.h>

static inline uint8_t lohuwika_memory_pattern(uint32_t addr)
{
	return (uint8_t)(addr ^ addr >> 8 ^ addr >> 16 ^ addr >> 24 ^ 0xA5u);
}

void lohuwika_memory_run(void);
