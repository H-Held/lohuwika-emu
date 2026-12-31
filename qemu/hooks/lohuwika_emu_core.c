/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/* Bridge core, see lohuwika_emu_core.h. */

#include "lohuwika_emu.h"
#include "lohuwika_emu_core.h"

#include <ctype.h>
#include <inttypes.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define UARTS 4
/* emu#021: 1024, the ESP32 ROM banner alone is 325 bytes, sent faster than
 * the line. emu#052: the models show a full FIFO at 128 waiting bytes; this
 * many wait only for firmware that does not check the fill level. */
#define TX_QUEUE 1024
#define RX_QUEUE 4096
#define PIN_QUEUE 4096
#define UNMODELLED 1024
/* emu#025: Wi-Fi messages waiting for their time. */
#define WIFI_QUEUE 64
/* Longest command line: "wifi <ps> <hex of LOHUWIKA_EMU_WIFI_MAX bytes>". */
#define LINE_MAX (2 * LOHUWIKA_EMU_WIFI_MAX + 64)
/* Flash wear (emu#050): 4 KiB sectors of up to 16 MiB flash. */
#define SECTOR_SIZE 4096u
#define SECTORS 4096u

struct tx {
	uint64_t start;
	uint64_t bit_ps;
	char format[4];
	uint8_t byte;
};

/* RX byte for <uart>, or with <by_pin> for whatever UART listens on GPIO
 * <uart> at its time (emu#040). */
struct rx {
	uint64_t time;
	unsigned uart;
	int by_pin;
	uint8_t byte;
};

/* 0: no lohuwika-emu object; the hooks do nothing (plain emulator use). */
static int active;
static struct lohuwika_emu_host host;
static uint64_t horizon = LOHUWIKA_EMU_NEVER;

/* TX per UART: bytes wait for their start bit (line busy until busy_until). */
static struct tx tx_queue[UARTS][TX_QUEUE];
static size_t tx_count[UARTS];
static uint64_t busy_until[UARTS];
/* emu#052: told when a byte starts and when the line becomes idle. */
static lohuwika_emu_tx_fn tx_handler[UARTS];
static void *tx_opaque[UARTS];
static int idle_due[UARTS];

/* RX bytes from lohuwika-emu, sorted by time, equal times in arrival order. */
static struct rx rx_queue[RX_QUEUE];
static size_t rx_count;
static lohuwika_emu_rx_fn rx_handler[UARTS];
static void *rx_opaque[UARTS];

/* UART pins of the GPIO matrix (emu#040), set by lohuwika_emu_uart_route. */
#define RX_PINS 1024
static int routed[UARTS];
static uint64_t route_tx[UARTS];
static int route_rx[UARTS];
/* GPIOs whose dropped RX bytes were logged (EMU013, once per pin). */
static unsigned char rx_unheard[RX_PINS];

/* Pin inputs from lohuwika-emu (emu#023), sorted like rx_queue. */
struct pin_input {
	uint64_t time;
	unsigned pin;
	int level;
	int touch; /* emu#074: touched or released, not a level */
};

static struct pin_input pin_queue[PIN_QUEUE];
static size_t pin_count;
static lohuwika_emu_input_fn input_handler;
static void *input_opaque;
/* The first run enqueues LOHUWIKA_EMU_PIN_START. */
static int started;
/* `power 1` from lohuwika-emu: power states are reported (emu#028). */
static int power_on;

/* GPIOs the engine mapped as `adc` (emu#047). */
static uint64_t adc_mapped;
/* Touch pads touched now (emu#074). */
static uint64_t touched;

struct wifi_msg {
	uint64_t time;
	size_t len;
	uint8_t data[LOHUWIKA_EMU_WIFI_MAX];
};

static struct wifi_msg wifi_queue[WIFI_QUEUE];
static size_t wifi_count;
static lohuwika_emu_wifi_fn wifi_handler;
static void *wifi_opaque;

static uint64_t unmodelled[UNMODELLED];
/* Erase count per sector; endurance 0: no limit. */
static uint32_t erases[SECTORS];
static uint32_t endurance;
static int endurance_error;
static size_t unmodelled_count;

#if defined(__GNUC__)
#define PRINTF_LIKE __attribute__((format(printf, 1, 2)))
#else
#define PRINTF_LIKE
#endif

static void say(const char *format, ...) PRINTF_LIKE;
static void fail(const char *format, ...) PRINTF_LIKE;

static void say(const char *format, ...)
{
	char line[256];
	va_list ap;
	va_start(ap, format);
	vsnprintf(line, sizeof line, format, ap);
	va_end(ap);
	host.write_line(host.ctx, line);
}

static void fail(const char *format, ...)
{
	char text[200];
	va_list ap;
	va_start(ap, format);
	vsnprintf(text, sizeof text, format, ap);
	va_end(ap);
	say("error %s", text);
	host.quit(host.ctx, 1);
}

/* emu#054: time reached while the waiting bytes go out after a reset; the
 * clock of the host stands still then. */
static uint64_t reset_ps;

static uint64_t now_ps(void)
{
	uint64_t now = host.now_ps(host.ctx);
	return now > reset_ps ? now : reset_ps;
}

static uint64_t next_wakeup(void)
{
	uint64_t next = horizon;
	for (unsigned uart = 0; uart < UARTS; uart++) {
		if (tx_count[uart] && tx_queue[uart][0].start < next)
			next = tx_queue[uart][0].start;
		if (idle_due[uart] && !tx_count[uart] && busy_until[uart] < next)
			next = busy_until[uart];
	}
	if (rx_count && rx_queue[0].time < next)
		next = rx_queue[0].time;
	if (pin_count && pin_queue[0].time < next)
		next = pin_queue[0].time;
	if (wifi_count && wifi_queue[0].time < next)
		next = wifi_queue[0].time;
	return next;
}

static void rearm(void)
{
	host.arm(host.ctx, next_wakeup());
}

static void add_rx(uint64_t time, unsigned uart, int by_pin, uint8_t byte)
{
	if (rx_count == RX_QUEUE)
		fail("EMU015 more than %d pending UART bytes", RX_QUEUE);
	size_t at = rx_count;
	while (at > 0 && rx_queue[at - 1].time > time) {
		rx_queue[at] = rx_queue[at - 1];
		at--;
	}
	rx_queue[at] = (struct rx){ .time = time, .uart = uart, .by_pin = by_pin, .byte = byte };
	rx_count++;
}

static void add_pin(uint64_t time, unsigned pin, int level, int touch)
{
	if (pin_count == PIN_QUEUE)
		fail("EMU015 more than %d pending pin inputs", PIN_QUEUE);
	size_t at = pin_count;
	while (at > 0 && pin_queue[at - 1].time > time) {
		pin_queue[at] = pin_queue[at - 1];
		at--;
	}
	pin_queue[at] = (struct pin_input){ .time = time, .pin = pin, .level = level,
					  .touch = touch };
	pin_count++;
}

/* "<hex>" into a new pending message at <time>; 0 on success. */
static int add_wifi(uint64_t time, const char *hex)
{
	size_t digits = strlen(hex);
	if (digits == 0 || digits % 2 || digits / 2 > LOHUWIKA_EMU_WIFI_MAX)
		return -1;
	if (wifi_count == WIFI_QUEUE)
		fail("EMU015 more than %d pending Wi-Fi messages", WIFI_QUEUE);
	struct wifi_msg msg = { .time = time, .len = digits / 2 };
	for (size_t i = 0; i < msg.len; i++) {
		unsigned byte;
		char pair[3] = { hex[2 * i], hex[2 * i + 1], 0 };
		char *end;
		byte = (unsigned)strtoul(pair, &end, 16);
		if (*end || !isxdigit((unsigned char)pair[0]) || !isxdigit((unsigned char)pair[1]))
			return -1;
		msg.data[i] = (uint8_t)byte;
	}
	size_t at = wifi_count;
	while (at > 0 && wifi_queue[at - 1].time > time) {
		wifi_queue[at] = wifi_queue[at - 1];
		at--;
	}
	wifi_queue[at] = msg;
	wifi_count++;
	return 0;
}

/* "<n>" (GPIO number) or "EN"; 0 on success. */
static int parse_pin(const char *text, unsigned *pin)
{
	if (!strcmp(text, "EN")) {
		*pin = LOHUWIKA_EMU_PIN_EN;
		return 0;
	}
	char *end;
	unsigned long n = strtoul(text, &end, 10);
	if (end == text || *end || n >= 1024)
		return -1;
	*pin = (unsigned)n;
	return 0;
}

/* " <gpio> <gpio>..." of `adc`; 0 on success. */
static int set_adc(const char *text)
{
	uint64_t pins = 0;
	while (*text) {
		char *end;
		if (*text != ' ' || !isdigit((unsigned char)text[1]))
			return -1;
		unsigned long pin = strtoul(text + 1, &end, 10);
		if (pin >= 64)
			return -1;
		pins |= 1ull << pin;
		text = end;
	}
	adc_mapped = pins;
	return 0;
}

/* Reads commands until a run with a horizon after now. */
static void wait_for_run(void)
{
	static char line[LINE_MAX];
	for (;;) {
		if (host.read_line(host.ctx, line, sizeof line) != 0)
			host.quit(host.ctx, 0);
		uint64_t ps;
		unsigned uart, byte, pin, level;
		char name[16];
		if (sscanf(line, "run %" SCNu64, &ps) == 1) {
			uint64_t now = now_ps();
			if (ps <= now) {
				say("stopped %" PRIu64 " horizon", now);
				continue;
			}
			if (!started) {
				/* After the inputs at time 0, which came before the first run. */
				started = 1;
				if (input_handler)
					add_pin(0, LOHUWIKA_EMU_PIN_START, 1, 0);
			}
			horizon = ps;
			rearm();
			return;
		} else if (sscanf(line, "input %" SCNu64 " %15s %u", &ps, name, &level) == 3 &&
			   level < 2 && parse_pin(name, &pin) == 0) {
			add_pin(ps, pin, (int)level, 0);
		} else if (sscanf(line, "touch %" SCNu64 " %u %u", &ps, &pin, &level) == 3 &&
			   pin < 64 && level < 2) {
			add_pin(ps, pin, (int)level, 1);
		} else if (sscanf(line, "uart %" SCNu64 " %u %u", &ps, &uart, &byte) == 3 &&
			   uart < UARTS && byte < 256) {
			add_rx(ps, uart, 0, (uint8_t)byte);
		} else if (sscanf(line, "rx %" SCNu64 " %u %u", &ps, &pin, &byte) == 3 &&
			   pin < RX_PINS && byte < 256) {
			add_rx(ps, pin, 1, (uint8_t)byte);
		} else if (!strncmp(line, "wifi ", 5) && sscanf(line, "wifi %" SCNu64, &ps) == 1 &&
			   strchr(line + 5, ' ') && add_wifi(ps, strchr(line + 5, ' ') + 1) == 0) {
			/* added */
		} else if (!strncmp(line, "adc", 3) && set_adc(line + 3) == 0) {
			/* set */
		} else if (sscanf(line, "power %u", &level) == 1 && level < 2) {
			power_on = (int)level;
		} else if (sscanf(line, "discard %" SCNu64, &ps) == 1) {
			while (rx_count && rx_queue[rx_count - 1].time > ps)
				rx_count--;
			while (pin_count && pin_queue[pin_count - 1].time > ps)
				pin_count--;
			while (wifi_count && wifi_queue[wifi_count - 1].time > ps)
				wifi_count--;
		} else if (sscanf(line, "endurance %u %15s", &level, name) == 2 && level > 0 &&
			   (!strcmp(name, "warn") || !strcmp(name, "error"))) {
			/* emu#050: limit per sector; reported once past it. */
			endurance = level;
			endurance_error = !strcmp(name, "error");
		} else if (!strcmp(line, "quit")) {
			host.quit(host.ctx, 0);
		} else {
			fail("EMU015 unknown command '%.60s'", line);
		}
	}
}

/* emu#040: an RX byte on GPIO <pin> reaches every UART that listens on it
 * now; none: EMU013 once per pin. */
static void deliver_by_pin(unsigned pin, uint8_t byte)
{
	int heard = 0;
	for (unsigned uart = 0; uart < UARTS; uart++) {
		if (!routed[uart] || route_rx[uart] != (int)pin)
			continue;
		heard = 1;
		if (rx_handler[uart])
			rx_handler[uart](rx_opaque[uart], byte);
		else
			say("log EMU013 UART RX byte 0x%02x dropped, no receiver on UART%u", byte, uart);
	}
	if (!heard && !rx_unheard[pin]) {
		rx_unheard[pin] = 1;
		say("log EMU013 UART RX bytes on GPIO%u dropped, no UART listens on this pin", pin);
	}
}

/* After an output line: stop at <time> and wait for the next run. */
static void stop_event(uint64_t time)
{
	say("stopped %" PRIu64 " event", time);
	horizon = LOHUWIKA_EMU_NEVER;
	wait_for_run();
}

/* Reports the first waiting byte of <uart> and stops there. */
static void send_first(unsigned uart)
{
	struct tx tx = tx_queue[uart][0];
	memmove(&tx_queue[uart][0], &tx_queue[uart][1],
		--tx_count[uart] * sizeof tx_queue[uart][0]);
	if (!routed[uart]) {
		say("uart %" PRIu64 " %u %" PRIu64 " %s %u", tx.start, uart, tx.bit_ps,
		    tx.format, tx.byte);
	} else if (route_tx[uart]) {
		/* emu#040: the pins of the route at the start bit. */
		char pins[200] = "";
		size_t used = 0;
		for (unsigned pin = 0; pin < 64; pin++) {
			if ((route_tx[uart] >> pin) & 1)
				used += (size_t)snprintf(pins + used, sizeof pins - used,
							 used ? ",%u" : "%u", pin);
		}
		say("uart %" PRIu64 " %u %" PRIu64 " %s %u %s", tx.start, uart, tx.bit_ps,
		    tx.format, tx.byte, pins);
	} else {
		/* Routed to no pin: the byte leaves the chip nowhere. */
		return;
	}
	stop_event(tx.start);
}

void lohuwika_emu_core_init(const struct lohuwika_emu_host *h)
{
	host = *h;
	active = 1;
}

void lohuwika_emu_core_start(void)
{
	say("ready");
	wait_for_run();
}

void lohuwika_emu_core_timer(void)
{
	for (;;) {
		uint64_t now = host.now_ps(host.ctx);
		/* Outputs first, then inputs, then the horizon (an output at the
		 * horizon is reported before "stopped ... horizon"). */
		unsigned first = UARTS;
		for (unsigned uart = 0; uart < UARTS; uart++) {
			if (tx_count[uart] && tx_queue[uart][0].start <= now &&
			    (first == UARTS || tx_queue[uart][0].start < tx_queue[first][0].start))
				first = uart;
		}
		if (first < UARTS) {
			send_first(first);
			if (tx_handler[first])
				tx_handler[first](tx_opaque[first]);
			continue;
		}
		for (unsigned uart = 0; uart < UARTS; uart++) {
			if (idle_due[uart] && !tx_count[uart] && busy_until[uart] <= now) {
				idle_due[uart] = 0;
				tx_handler[uart](tx_opaque[uart]);
			}
		}
		/* Pin inputs before UART bytes of the same time. */
		if (pin_count && pin_queue[0].time <= now &&
		    !(rx_count && rx_queue[0].time < pin_queue[0].time)) {
			struct pin_input in = pin_queue[0];
			memmove(&pin_queue[0], &pin_queue[1], --pin_count * sizeof pin_queue[0]);
			if (in.touch)
				touched = (touched & ~(1ull << in.pin)) | (uint64_t)in.level << in.pin;
			else if (input_handler)
				input_handler(input_opaque, in.pin, in.level);
			continue;
		}
		if (rx_count && rx_queue[0].time <= now) {
			struct rx rx = rx_queue[0];
			memmove(&rx_queue[0], &rx_queue[1], --rx_count * sizeof rx_queue[0]);
			if (rx.by_pin) {
				deliver_by_pin(rx.uart, rx.byte);
				continue;
			}
			if (rx_handler[rx.uart])
				rx_handler[rx.uart](rx_opaque[rx.uart], rx.byte);
			else
				say("log EMU013 UART RX byte 0x%02x dropped, no receiver on UART%u", rx.byte,
				    rx.uart);
			continue;
		}
		/* Wi-Fi messages after pins and UART bytes of the same time. */
		if (wifi_count && wifi_queue[0].time <= now &&
		    !(rx_count && rx_queue[0].time <= wifi_queue[0].time) &&
		    !(pin_count && pin_queue[0].time <= wifi_queue[0].time)) {
			static struct wifi_msg msg;
			msg = wifi_queue[0];
			memmove(&wifi_queue[0], &wifi_queue[1], --wifi_count * sizeof wifi_queue[0]);
			if (wifi_handler)
				wifi_handler(wifi_opaque, msg.data, msg.len);
			continue;
		}
		if (horizon <= now) {
			say("stopped %" PRIu64 " horizon", horizon);
			horizon = LOHUWIKA_EMU_NEVER;
			wait_for_run();
			continue;
		}
		break;
	}
	rearm();
}

void lohuwika_emu_core_reset(void)
{
	if (!active)
		return;
	for (;;) {
		unsigned first = UARTS;
		for (unsigned uart = 0; uart < UARTS; uart++) {
			if (tx_count[uart] && (first == UARTS ||
					       tx_queue[uart][0].start < tx_queue[first][0].start))
				first = uart;
		}
		if (first == UARTS)
			return;
		uint64_t start = tx_queue[first][0].start;
		if (start > horizon) {
			reset_ps = horizon;
			say("stopped %" PRIu64 " horizon", horizon);
			horizon = LOHUWIKA_EMU_NEVER;
			wait_for_run();
			continue;
		}
		if (start > reset_ps)
			reset_ps = start;
		send_first(first);
	}
}

/* ------------------------------------------------------------ lohuwika_emu.h */

int lohuwika_emu_register(const struct lohuwika_emu_model *model)
{
	if (!model || model->abi != LOHUWIKA_EMU_ABI) {
		if (!active)
			return -1;
		fail("EMU016 ABI version mismatch: device model %d, bridge %d", model ? model->abi : 0,
		     LOHUWIKA_EMU_ABI);
		return -1;
	}
	return 0;
}

void lohuwika_emu_pin(const struct lohuwika_emu_model *model, unsigned pin, int level)
{
	(void)model;
	if (!active)
		return;
	uint64_t now = host.now_ps(host.ctx);
	say("edge %" PRIu64 " %u %d", now, pin, level ? 1 : 0);
	stop_event(now);
}

void lohuwika_emu_pwm(const struct lohuwika_emu_model *model, const char *channel, unsigned pin,
		    uint64_t period_ps, uint64_t high_ps, int active_high)
{
	(void)model;
	if (!active)
		return;
	uint64_t now = host.now_ps(host.ctx);
	if (period_ps == 0 || high_ps > period_ps)
		fail("EMU015 PWM %s: period %" PRIu64 " ps, high %" PRIu64 " ps", channel, period_ps,
		     high_ps);
	say("pwm %" PRIu64 " %s %u %" PRIu64 " %" PRIu64 " %d", now, channel, pin, period_ps, high_ps,
	    active_high ? 1 : 0);
	stop_event(now);
}

/* Bits per frame of a format like "8N1": start, data, parity, stop. */
static unsigned frame_bits(const char *format)
{
	unsigned data = (unsigned)(format[0] - '0');
	unsigned parity = format[1] == 'N' ? 0 : 1;
	unsigned stop = (unsigned)(format[2] - '0');
	return 1 + data + parity + stop;
}

void lohuwika_emu_uart_tx(const struct lohuwika_emu_model *model, unsigned uart, uint8_t byte,
			uint64_t bit_ps, const char *format)
{
	(void)model;
	if (!active)
		return;
	if (uart >= UARTS)
		return;
	if (tx_count[uart] == TX_QUEUE)
		fail("EMU015 UART%u: more than %d bytes wait for the line", uart, TX_QUEUE);
	uint64_t now = host.now_ps(host.ctx);
	uint64_t start = busy_until[uart] > now ? busy_until[uart] : now;
	struct tx *tx = &tx_queue[uart][tx_count[uart]++];
	tx->start = start;
	tx->bit_ps = bit_ps;
	snprintf(tx->format, sizeof tx->format, "%.3s", format);
	tx->byte = byte;
	busy_until[uart] = start + frame_bits(tx->format) * bit_ps;
	idle_due[uart] = tx_handler[uart] != NULL;
	/* A byte that starts now is reported at once; later ones by the timer. */
	if (start == now)
		lohuwika_emu_core_timer();
	else
		rearm();
}

unsigned lohuwika_emu_uart_tx_waiting(const struct lohuwika_emu_model *model, unsigned uart)
{
	(void)model;
	if (!active || uart >= UARTS)
		return 0;
	uint64_t now = now_ps();
	unsigned waiting = (unsigned)tx_count[uart];
	for (size_t i = 0; i < tx_count[uart] && tx_queue[uart][i].start <= now; i++)
		waiting--;
	return waiting;
}

int lohuwika_emu_uart_tx_busy(const struct lohuwika_emu_model *model, unsigned uart)
{
	(void)model;
	return active && uart < UARTS && busy_until[uart] > now_ps();
}

void lohuwika_emu_uart_tx_handler(const struct lohuwika_emu_model *model, unsigned uart,
				lohuwika_emu_tx_fn handler, void *opaque)
{
	(void)model;
	if (uart < UARTS) {
		tx_handler[uart] = handler;
		tx_opaque[uart] = opaque;
	}
}

void lohuwika_emu_uart_rx_handler(const struct lohuwika_emu_model *model, unsigned uart,
				lohuwika_emu_rx_fn handler, void *opaque)
{
	(void)model;
	if (uart < UARTS) {
		rx_handler[uart] = handler;
		rx_opaque[uart] = opaque;
	}
}

void lohuwika_emu_uart_route(const struct lohuwika_emu_model *model, unsigned uart,
			   uint64_t tx_pins, int rx_pin)
{
	(void)model;
	/* Kept also before the bridge starts: the GPIO model reports the
	 * routes of its reset, which may come first. */
	if (uart >= UARTS)
		return;
	routed[uart] = 1;
	route_tx[uart] = tx_pins;
	route_rx[uart] = rx_pin;
}

void lohuwika_emu_uart_dropped(const struct lohuwika_emu_model *model, unsigned uart, uint8_t byte)
{
	(void)model;
	(void)uart;
	if (active)
		say("log EMU013 UART RX byte 0x%02x dropped, receiver disabled", byte);
}

void lohuwika_emu_unmodelled_write(const struct lohuwika_emu_model *model, uint64_t addr)
{
	(void)model;
	if (!active)
		return;
	for (size_t i = 0; i < unmodelled_count; i++) {
		if (unmodelled[i] == addr)
			return;
	}
	if (unmodelled_count < UNMODELLED)
		unmodelled[unmodelled_count++] = addr;
	say("log EMU017 write to unmodelled register 0x%08" PRIx64 " ignored", addr);
}

int lohuwika_emu_input_handler(const struct lohuwika_emu_model *model, lohuwika_emu_input_fn handler,
			     void *opaque)
{
	(void)model;
	if (!active)
		return -1;
	input_handler = handler;
	input_opaque = opaque;
	return 0;
}

void lohuwika_emu_power(const struct lohuwika_emu_model *model, const char *domain, const char *state,
		      uint64_t clock_hz, const char *detail)
{
	(void)model;
	if (!active || !power_on)
		return;
	uint64_t now = host.now_ps(host.ctx);
	if (detail)
		say("power %" PRIu64 " %.32s %.32s %" PRIu64 " %.64s", now, domain, state, clock_hz,
		    detail);
	else
		say("power %" PRIu64 " %.32s %.32s %" PRIu64, now, domain, state, clock_hz);
	stop_event(now);
}

void lohuwika_emu_sleep(const struct lohuwika_emu_model *model, const char *state)
{
	(void)model;
	if (!active)
		return;
	uint64_t now = host.now_ps(host.ctx);
	say("sleep %" PRIu64 " %.32s", now, state);
	stop_event(now);
}

void lohuwika_emu_flash_erase(const struct lohuwika_emu_model *model, uint64_t offset, uint64_t len)
{
	(void)model;
	if (!active || len == 0)
		return;
	uint64_t first = offset / SECTOR_SIZE;
	uint64_t last = (offset + len - 1) / SECTOR_SIZE;
	for (uint64_t sector = first; sector <= last && sector < SECTORS; sector++) {
		if (erases[sector] == UINT32_MAX)
			continue;
		erases[sector]++;
		if (endurance == 0 || erases[sector] != endurance + 1)
			continue;
		/* First erase past the endurance of this sector. */
		if (endurance_error)
			fail("EMU046 erase %" PRIu32 " of flash sector 0x%06" PRIx64
			     " exceeds the endurance of %" PRIu32 " cycles",
			     erases[sector], sector * SECTOR_SIZE, endurance);
		say("log EMU045 erase %" PRIu32 " of flash sector 0x%06" PRIx64
		    " exceeds the endurance of %" PRIu32 " cycles",
		    erases[sector], sector * SECTOR_SIZE, endurance);
	}
}

int lohuwika_emu_sample(const struct lohuwika_emu_model *model, unsigned pin, unsigned unit,
		      unsigned channel, int64_t *microvolts)
{
	(void)model;
	if (!active)
		return -1;
	if (pin >= 64 || !((adc_mapped >> pin) & 1)) {
		say("log EMU012 ADC%u channel %u is GPIO%u, not mapped with mode 'adc'", unit, channel,
		    pin);
		fail("EMU012 ADC channel %u has no mapped node", channel);
	}
	say("sample %" PRIu64 " %u", host.now_ps(host.ctx), pin);
	char line[64];
	if (host.read_line(host.ctx, line, sizeof line) != 0 || !strcmp(line, "quit"))
		host.quit(host.ctx, 0);
	char rest;
	if (sscanf(line, "value %" SCNd64 "%c", microvolts, &rest) != 1)
		fail("EMU015 expected 'value', got '%.40s'", line);
	return 0;
}

uint64_t lohuwika_emu_adc_pins(const struct lohuwika_emu_model *model)
{
	(void)model;
	return adc_mapped;
}

void lohuwika_emu_dac(const struct lohuwika_emu_model *model, unsigned pin, int on,
		    int64_t microvolts)
{
	(void)model;
	if (!active)
		return;
	uint64_t now = host.now_ps(host.ctx);
	say("dac %" PRIu64 " %u %d %" PRId64, now, pin, on ? 1 : 0, on ? microvolts : 0);
	stop_event(now);
}

uint64_t lohuwika_emu_touched(const struct lohuwika_emu_model *model)
{
	(void)model;
	return touched;
}

void lohuwika_emu_fail(const struct lohuwika_emu_model *model, const char *code, const char *text)
{
	(void)model;
	if (active)
		fail("%s %s", code, text);
}

void lohuwika_emu_wifi_tx(const struct lohuwika_emu_model *model, const uint8_t *msg, size_t len)
{
	(void)model;
	if (!active)
		return;
	if (len == 0 || len > LOHUWIKA_EMU_WIFI_MAX)
		fail("EMU015 Wi-Fi message of %zu bytes (1 to %d)", len, LOHUWIKA_EMU_WIFI_MAX);
	static char line[LINE_MAX];
	static const char hex[] = "0123456789abcdef";
	uint64_t now = host.now_ps(host.ctx);
	int at = snprintf(line, sizeof line, "wifi %" PRIu64 " ", now);
	for (size_t i = 0; i < len; i++) {
		line[at++] = hex[msg[i] >> 4];
		line[at++] = hex[msg[i] & 15];
	}
	line[at] = 0;
	host.write_line(host.ctx, line);
	stop_event(now);
}

int lohuwika_emu_wifi_rx_handler(const struct lohuwika_emu_model *model, lohuwika_emu_wifi_fn handler,
			       void *opaque)
{
	(void)model;
	if (!active)
		return -1;
	wifi_handler = handler;
	wifi_opaque = opaque;
	return 0;
}
