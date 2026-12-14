// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// lohuwika_gpio_in (emu#046): GPIO inputs and interrupts, one source for
// ESP32 and ESP32-S3. Test: cli/tests/esp32/gpio_in.rs.
//
// Input pins, no pull, interrupt type:
//
//   index  ESP32   ESP32-S3  interrupt
//   0      GPIO4   GPIO4     rising edge
//   1      GPIO5   GPIO5     falling edge
//   2      GPIO18  GPIO6     any edge
//   3      GPIO19  GPIO7     high level (ISR disables it after the first)
//   4      GPIO36  GPIO40    rising edge (GPIO_IN1, GPIO_STATUS1)
//   5      GPIO21  GPIO8     none (read only)
//
// Output on UART0 (esp_rom_printf), one line each:
//
//   gpio_in ready                  after the setup
//   irq <gpio> <level> <mask>      per interrupt: level read in the ISR,
//                                  mask bit i = level of pin index i (hex),
//                                  read by the main task
//
// The ISR only queues; the main task prints.

#pragma once

void lohuwika_gpio_in_run(void);
