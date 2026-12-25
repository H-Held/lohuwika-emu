/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * QEMU side of the lohuwika-emu bridge (emu#006): object "lohuwika-emu".
 *
 *   qemu-system-xtensa ... -icount shift=2,sleep=off,align=off \
 *       -object lohuwika-emu,id=lohuwika
 *
 * The line protocol runs on stdin/stdout (keep -serial and -monitor off
 * stdio). With wifi=on (emu#025) the device lohuwika-wifi is added to the
 * esp32 or esp32s3 machine (lohuwika_wifi.h). Time is the virtual clock, which -icount makes a pure function
 * of the executed instructions. The core (lohuwika_emu_core.c) blocks this
 * thread while lohuwika-emu decides; the virtual clock does not move then.
 */

#include "qemu/osdep.h"
#include "qemu/notify.h"
#include "qemu/timer.h"
#include "qapi/error.h"
#include "qom/object_interfaces.h"
#include "sysemu/cpu-timers.h"
#include "sysemu/sysemu.h"
#include "hw/misc/lohuwika_emu_core.h"
#include "hw/misc/lohuwika_wifi.h"

#define TYPE_LOHUWIKA_EMU "lohuwika-emu"

static QEMUTimer *wakeup;
static bool wifi;

static uint64_t host_now_ps(void *ctx)
{
	return (uint64_t)qemu_clock_get_ns(QEMU_CLOCK_VIRTUAL) * 1000;
}

static void host_arm(void *ctx, uint64_t ps)
{
	if (ps == LOHUWIKA_EMU_NEVER) {
		timer_del(wakeup);
	} else {
		/* Round up: the clock counts ns. */
		timer_mod_ns(wakeup, (int64_t)(ps / 1000 + (ps % 1000 != 0)));
	}
}

static int host_read_line(void *ctx, char *buf, size_t size)
{
	if (!fgets(buf, (int)size, stdin)) {
		return -1;
	}
	buf[strcspn(buf, "\r\n")] = 0;
	return 0;
}

static void host_write_line(void *ctx, const char *line)
{
	fputs(line, stdout);
	fputc('\n', stdout);
	fflush(stdout);
}

static void host_quit(void *ctx, int status)
{
	fflush(stdout);
	fflush(stderr);
	_exit(status);
}

static void wakeup_cb(void *opaque)
{
	lohuwika_emu_core_timer();
}

/* Runs after the machine is built and the options (-icount) are applied;
 * no instruction has run yet. */
static void machine_done(Notifier *notifier, void *data)
{
	if (!icount_enabled()) {
		host_write_line(NULL, "error EMU015 lohuwika-emu needs -icount (deterministic virtual time)");
		host_quit(NULL, 1);
	}
	if (wifi && lohuwika_wifi_attach() != 0) {
		host_write_line(NULL, "error EMU015 lohuwika-emu wifi=on needs the esp32 or esp32s3 machine");
		host_quit(NULL, 1);
	}
	wakeup = timer_new_ns(QEMU_CLOCK_VIRTUAL, wakeup_cb, NULL);
	lohuwika_emu_core_start();
}

static Notifier machine_done_notifier = { .notify = machine_done };

static void lohuwika_emu_complete(UserCreatable *uc, Error **errp)
{
	static bool created;
	if (created) {
		error_setg(errp, "only one lohuwika-emu object");
		return;
	}
	created = true;
	const struct lohuwika_emu_host host = {
		.ctx = NULL,
		.now_ps = host_now_ps,
		.arm = host_arm,
		.read_line = host_read_line,
		.write_line = host_write_line,
		.quit = host_quit,
	};
	lohuwika_emu_core_init(&host);
	qemu_add_machine_init_done_notifier(&machine_done_notifier);
}

static bool get_wifi(Object *obj, Error **errp)
{
	return wifi;
}

static void set_wifi(Object *obj, bool value, Error **errp)
{
	wifi = value;
}

static void lohuwika_emu_class_init(ObjectClass *oc, void *data)
{
	UserCreatableClass *ucc = USER_CREATABLE_CLASS(oc);
	ucc->complete = lohuwika_emu_complete;
	object_class_property_add_bool(oc, "wifi", get_wifi, set_wifi);
}

static const TypeInfo lohuwika_emu_info = {
	.name = TYPE_LOHUWIKA_EMU,
	.parent = TYPE_OBJECT,
	.instance_size = sizeof(Object),
	.class_init = lohuwika_emu_class_init,
	.interfaces = (InterfaceInfo[]) {
		{ TYPE_USER_CREATABLE },
		{ }
	},
};

static void lohuwika_emu_register_types(void)
{
	type_register_static(&lohuwika_emu_info);
}

type_init(lohuwika_emu_register_types)
