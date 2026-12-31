/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * Bridge core inside the emulator (emu#006): implements lohuwika_emu.h,
 * keeps the line protocol to lohuwika-emu and the pending inputs. Plain C,
 * no emulator headers: the emulator gives time, one timer and stdio
 * through struct lohuwika_emu_host (QEMU: lohuwika_emu_qemu.c; ABI test:
 * bridge/tests/abi/host.c).
 *
 * Lines to lohuwika-emu (stdout), times in ps:
 *   ready                                  machine built, waiting for run
 *   edge <ps> <gpio> <0|1>                 output level change
 *   pwm <ps> <channel> <gpio> <period_ps> <high_ps> <1|0>
 *                                          PWM from <ps>; last: active high
 *   uart <ps> <uart> <bit_ps> <format> <byte> [<gpio>,...]
 *                                          start bit of a TX byte; with the
 *                                          pins once the UART is routed (emu#040)
 *   wifi <ps> <hex>                        Wi-Fi message of the firmware (emu#025)
 *   power <ps> <domain> <state> <hz> [<detail>]
 *                                          power state (emu#028), hz 0: none
 *   sample <ps> <gpio>                     ADC conversion (emu#047), waits for
 *                                          `value`, the run goes on after it
 *   dac <ps> <gpio> <0|1> <uV>             DAC output on or off (emu#074)
 *   stopped <ps> <event|horizon>
 *   log <code> <text>                      one line for stderr
 *   error <code> <text>                    fatal, the emulator exits 1
 *
 * Lines from lohuwika-emu (stdin):
 *   run <ps>                               run until <ps> or the first output
 *   uart <ps> <uart> <byte>                RX byte for <uart> at <ps> (pending)
 *   rx <ps> <gpio> <byte>                  RX byte on <gpio> at <ps> for the UARTs
 *                                          that listen there then (pending, emu#040)
 *   input <ps> <gpio|EN> <0|1>             input level from <ps> (pending, emu#023)
 *   wifi <ps> <hex>                        Wi-Fi message for the firmware at <ps>
 *                                          (pending, emu#025)
 *   touch <ps> <gpio> <0|1>                touch pad touched from <ps> (pending, emu#074)
 *   adc <gpio>...                          pins with a mapped node (emu#047)
 *   value <uV>                             answer to the open sample
 *   discard <ps>                           drop pending inputs after <ps>
 *   power <0|1>                            report power states (default 0)
 *   quit                                   exit 0
 *
 * Every output stops the run: the emulator thread waits in
 * lohuwika_emu_core_wait() for the next run. So no instruction runs between
 * an output and the answer of lohuwika-emu, and two runs give the same lines.
 */

#ifndef LOHUWIKA_EMU_CORE_H
#define LOHUWIKA_EMU_CORE_H

#include <stddef.h>
#include <stdint.h>

#define LOHUWIKA_EMU_NEVER UINT64_MAX

struct lohuwika_emu_host {
	void *ctx;
	/* Virtual time in ps. */
	uint64_t (*now_ps)(void *ctx);
	/* One timer: call lohuwika_emu_core_timer() at <ps> (LOHUWIKA_EMU_NEVER: off). */
	void (*arm)(void *ctx, uint64_t ps);
	/* One line without '\n' into <buf>; 0, or -1 at end of input. */
	int (*read_line)(void *ctx, char *buf, size_t size);
	/* One line, '\n' added, flushed. */
	void (*write_line)(void *ctx, const char *line);
	/* Ends the emulator with <status>. Does not return. */
	void (*quit)(void *ctx, int status);
};

void lohuwika_emu_core_init(const struct lohuwika_emu_host *host);

/* Writes "ready" and waits for the first run. */
void lohuwika_emu_core_start(void);

/* The timer of the host fired. */
void lohuwika_emu_core_timer(void);

/* The guest reset the chip and the emulator is about to end (emu#054): sends
 * the UART bytes that still wait for the line at their times, over as many
 * runs as needed. The cores do not run meanwhile, pending inputs are not
 * delivered. Returns when no byte waits. */
void lohuwika_emu_core_reset(void);

#endif
