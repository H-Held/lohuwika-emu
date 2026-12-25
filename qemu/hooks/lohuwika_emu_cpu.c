/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * Power state of the CPU (emu#028): "idle" at a WAITI that halts core 0,
 * "active <hz>" when it wakes up or the firmware changes the CPU clock.
 * emu#063: the sleep states of the chip, until their end nothing else.
 * emu#073: every sleep change also as a `sleep` line, also without `power 1`.
 * The time is the virtual clock at the instruction (WAITI ends its
 * translation block, -icount counts it exactly). The core reports the
 * `power` lines only after `power 1` from lohuwika-emu.
 */

#include <stddef.h>

#include "lohuwika_emu.h"
#include "lohuwika_emu_cpu.h"

static const struct lohuwika_emu_model model = { LOHUWIKA_EMU_ABI, "cpu" };
static uint64_t clock_hz;
static int idle;
static int asleep;

void lohuwika_emu_cpu_waiti(int index)
{
	if (index != 0 || idle || asleep)
		return;
	idle = 1;
	lohuwika_emu_power(&model, "cpu", "idle", 0, NULL);
}

void lohuwika_emu_cpu_wake(int index)
{
	if (index != 0 || !idle || asleep)
		return;
	idle = 0;
	lohuwika_emu_power(&model, "cpu", "active", clock_hz, NULL);
}

void lohuwika_emu_cpu_sleep(const char *state)
{
	asleep = 1;
	lohuwika_emu_power(&model, "cpu", state, 0, NULL);
	lohuwika_emu_sleep(&model, state);
}

void lohuwika_emu_cpu_sleep_end(void)
{
	if (!asleep)
		return;
	asleep = 0;
	idle = 0;
	lohuwika_emu_power(&model, "cpu", "active", clock_hz, NULL);
	lohuwika_emu_sleep(&model, "active");
}

void lohuwika_emu_cpu_clock_reset(uint64_t hz)
{
	clock_hz = hz;
}

void lohuwika_emu_cpu_clock(uint64_t hz)
{
	if (hz == clock_hz)
		return;
	clock_hz = hz;
	if (!idle && !asleep)
		lohuwika_emu_power(&model, "cpu", "active", clock_hz, NULL);
}
