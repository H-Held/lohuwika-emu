// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// lohuwika_validate (emu#045 part B): run-time checks of the `validate`
// firmware, one source for ESP32 and ESP32-S3. Doc:
// docs/esp32-validation-runtime.md.
//
// Output on UART0, one value per line:
//
//   VAL <key> <value>
//
// After boot: chip, reset_reason, app_main_us, app_main_ccount,
// cpu_ticks_per_us, then "VAL ready 1". Then one command per line on UART0
// RX ("<name>[ <n>]\n"); each command ends with "VAL <name>_done 1" unless
// it crashes the chip on purpose:
//
//   heap          heap sizes, flash and PSRAM size, malloc until NULL
//   nvs <n>       the same NVS key written and committed n times
//   wear <n>      phy_init sector erased, written, read back n times
//   isr_printf    printf() in an esp_timer ISR callback
//   isr_rom <n>   esp_rom_printf() in an esp_timer ISR, n times, 1 ms apart
//   flood <n>     n bytes printf() at once (lines of 50 bytes), time taken
//   mixed <n>     ISR "!" every 1 ms for n ms; main prints 600 bytes at once
//   compute       int wrap, float/double timing, cycle counter
//   div0          integer division by zero
//   wifi          esp_wifi_init, set_mode(STA), start
//
// Calls lohuwika_mem_start() first: the lohuwika_mem lines are on UART0 too.

#pragma once

void lohuwika_validate_run(void);
