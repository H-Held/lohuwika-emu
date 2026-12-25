/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * Power state of the CPU (emu#028), for the Xtensa CPU and the clock
 * models. Only core 0 (PRO CPU) is reported, as domain "cpu".
 */

#ifndef LOHUWIKA_EMU_CPU_H
#define LOHUWIKA_EMU_CPU_H

#include <stdint.h>

/* WAITI of core <index> halts it: "idle". */
void lohuwika_emu_cpu_waiti(int index);
/* Core <index> leaves the halt of a WAITI: "active" with its clock. */
void lohuwika_emu_cpu_wake(int index);
/* The chip sleeps (emu#063): <state> "light_sleep" or "deep_sleep". Until
 * the end nothing else is reported. */
void lohuwika_emu_cpu_sleep(const char *state);
/* The sleep ends: "active" with the clock. */
void lohuwika_emu_cpu_sleep_end(void);
/* CPU clock from reset, not reported. */
void lohuwika_emu_cpu_clock_reset(uint64_t hz);
/* The firmware set the CPU clock: "active <hz>" when it changed. */
void lohuwika_emu_cpu_clock(uint64_t hz);

#endif
