// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// lohuwika-emu-simavr: runs ATmega328P firmware in simavr for lohuwika-emu.
//
// Usage: lohuwika-emu-simavr <firmware.hex|firmware.elf>
//
// lohuwika-emu starts this program as a child process. The protocol endpoint
// (framing, encodings, states, timeouts) stays in lohuwika-emu; this program
// gets the protocol messages that concern the emulator as text lines on
// stdin and answers on stdout. All times are CPU cycles (16 MHz, 1 cycle =
// 62500 ps); lohuwika-emu converts them.
//
//   stdin                         meaning
//   adc <channel>...              ADC channels with a mapped node (once)
//   uart <cycle> <byte>           byte from the engine for RXD0 (pending)
//   pin <cycle> <pin> <0|1>       input level from the engine (pending)
//   run <cycle>                   advance until <cycle> or the first output
//   value <millivolts>            answer to the open sample
//   discard <cycle>               drop pending inputs after <cycle>
//   pwm                           report timer PWM as `pwm` (once, before run)
//   notice <n>                    EMU035 for more than n PWM edges per run (0: off)
//   quit                          end
//
//   stdout                        meaning
//   ready                         firmware loaded
//   edge <cycle> <pin> <0|1>      output pin change
//   pwm <cycle> <channel> <pin> <period_ps> <high_ps> <1|0>
//                                 timer PWM from cycle on (1: active high),
//                                 until the next pwm or edge of the pin
//   uart <cycle> <pin> <cpb> <format> <b>
//                                 byte sent by USART0: start bit at cycle,
//                                 <cpb> cycles per bit, format like 8N1
//   sample <cycle> <pin>          ADC conversion, waits for `value`
//   power <cycle> cpu <state> <hz>
//                                 CPU power state change (emu#028): the
//                                 sleep mode of SMCR at SLEEP (hz 0),
//                                 `active` (hz 16000000) on wake-up
//   stopped <cycle> <event|horizon>
//   log <code> <text>             one warning line for stderr
//   note <code> <text>            one notice line for stderr
//   error <code> <text>           fatal, the program exits with 1
//
// Time is the simavr cycle counter only (no wall clock): two runs give the
// same lines.

#include <ctype.h>
#include <errno.h>
#include <fcntl.h>
#include <gelf.h>
#include <inttypes.h>
#include <libelf.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#include "avr_adc.h"
#include "avr_ioport.h"
#include "avr_uart.h"
#include "sim_avr.h"
#include "sim_elf.h"
#include "sim_hex.h"

#define MCU "atmega328p"
#define FREQUENCY 16000000
#define CYCLE_PS 62500
#define AVCC_MV 5000

// Data space addresses of the ATmega328P (datasheet, register summary).
#define DDRB 0x24
#define DDRC 0x27
#define DDRD 0x2A
#define UCSR0B 0xC1
#define UCSR0C 0xC2
#define UBRR0L 0xC4
#define UBRR0H 0xC5
#define UCSR0A 0xC0
#define RXEN0 4
#define U2X0 1
#define SMCR 0x53

static avr_t *avr;
static const char *firmware_path;

// ---------------------------------------------------------------- line protocol

static void say(const char *format, ...)
{
	va_list ap;
	va_start(ap, format);
	vfprintf(stdout, format, ap);
	va_end(ap);
	fputc('\n', stdout);
	fflush(stdout);
}

// Next command line from stdin without line end; 0 at end of input.
static int read_line(char *line, size_t size)
{
	if (!fgets(line, (int)size, stdin))
		return 0;
	line[strcspn(line, "\r\n")] = 0;
	return 1;
}

static void fatal(const char *code, const char *format, ...)
{
	char text[512];
	va_list ap;
	va_start(ap, format);
	vsnprintf(text, sizeof text, format, ap);
	va_end(ap);
	say("error %s %s", code, text);
	exit(1);
}

// simavr messages go to stderr, never to the line protocol on stdout.
static void quiet_logger(avr_t *a, const int level, const char *format, va_list ap)
{
	(void)a;
	// Overrun: EMU033 on the line protocol instead (emu#042).
	if (strstr(format, "RX buffer overrun"))
		return;
	if (level <= LOG_ERROR)
		vfprintf(stderr, format, ap);
}

// ---------------------------------------------------------------- events

enum kind { EV_EDGE, EV_UART, EV_POWER, EV_PWM };

struct event {
	uint64_t cycle;
	enum kind kind;
	char pin[4];
	int level;
	unsigned cycles_per_bit;
	char format[4];
	unsigned byte;
	const char *state; // EV_POWER
	unsigned hz;       // EV_POWER, 0: no clock
	const char *channel;   // EV_PWM, `level`: active level
	uint64_t period, high; // EV_PWM, cycles
};

#define MAX_EVENTS 4096
static struct event events[MAX_EVENTS];
static int n_events;

static void push_event(struct event e)
{
	if (n_events == MAX_EVENTS)
		fatal("EMU015", "too many output events in one step");
	// Keep the list sorted by cycle (stable for equal cycles).
	int i = n_events;
	while (i > 0 && events[i - 1].cycle > e.cycle) {
		events[i] = events[i - 1];
		i--;
	}
	events[i] = e;
	n_events++;
}

// ---------------------------------------------------------------- power

// emu#028: the CPU state as reported last (0 active, 1 asleep).
static int asleep;

static void push_power(uint64_t cycle, const char *state, unsigned hz)
{
	struct event e = {.cycle = cycle, .kind = EV_POWER, .state = state, .hz = hz};
	push_event(e);
}

// Sleep mode bits SM2..0 of SMCR (datasheet 10.11.1). simavr sleeps on
// SLEEP whatever SE says, and keeps every peripheral running.
static const char *sleep_state(void)
{
	static const char *const modes[8] = {
		"idle",    "adc_noise_reduction", "power_down", "power_save",
		"sleep_4", "sleep_5",             "standby",    "extended_standby",
	};
	return modes[(avr->data[SMCR] >> 1) & 7];
}

// Deterministic sleep: simavr's default sleep waits for the wall clock and
// then adds one cycle. Here it does not wait, and it takes the extra cycle
// back so the CPU wakes exactly at the cycle of the next timer.
//
// The first call after SLEEP reports the sleep state at the SLEEP cycle and
// does not sleep at all (simavr adds 1 + how_long afterwards): the run stops
// at that event, before time moves on, so inputs after it still come in
// time. The next call sleeps.
static void exact_sleep(avr_t *a, avr_cycle_count_t how_long)
{
	if (!asleep) {
		asleep = 1;
		push_power(a->cycle - 1, sleep_state(), 0);
		a->cycle -= 1 + how_long;
		return;
	}
	if (how_long > 0)
		a->cycle -= 1;
}

// ---------------------------------------------------------------- pins

struct pin {
	char name[4];
	char port;
	int bit;
	int ddr;
	int level;    // last edge, sent or queued
	int reported; // last edge sent
};

static struct pin pins[] = {
	{"PB0", 'B', 0, DDRB, 0, 0}, {"PB1", 'B', 1, DDRB, 0, 0}, {"PB2", 'B', 2, DDRB, 0, 0},
	{"PB3", 'B', 3, DDRB, 0, 0}, {"PB4", 'B', 4, DDRB, 0, 0}, {"PB5", 'B', 5, DDRB, 0, 0},
	{"PC0", 'C', 0, DDRC, 0, 0}, {"PC1", 'C', 1, DDRC, 0, 0}, {"PC2", 'C', 2, DDRC, 0, 0},
	{"PC3", 'C', 3, DDRC, 0, 0}, {"PC4", 'C', 4, DDRC, 0, 0}, {"PC5", 'C', 5, DDRC, 0, 0},
	{"PD0", 'D', 0, DDRD, 0, 0}, {"PD1", 'D', 1, DDRD, 0, 0}, {"PD2", 'D', 2, DDRD, 0, 0},
	{"PD3", 'D', 3, DDRD, 0, 0}, {"PD4", 'D', 4, DDRD, 0, 0}, {"PD5", 'D', 5, DDRD, 0, 0},
	{"PD6", 'D', 6, DDRD, 0, 0}, {"PD7", 'D', 7, DDRD, 0, 0},
};
#define N_PINS (int)(sizeof pins / sizeof pins[0])

// ---------------------------------------------------------------- timer PWM

// emu#009: the PWM of Timer0, 1 and 2 from their registers (datasheet
// chapters 15, 16, 18). The bridge keeps its own model instead of reading
// simavr's edges: simavr 1.7 counts phase correct modes like fast PWM, holds
// the pin low at OCR = TOP and ignores OCR1x writes with ICR1 as TOP.
//
// The edges of simavr on a pin with a PWM are dropped. With the command
// `pwm` a running PWM is reported as `pwm` lines. Without it the bridge sends
// the edges of the model (emu#070), at their exact cycle, and only the edges
// that change the level.

enum slope { SLOPE_NONE, SLOPE_FAST, SLOPE_PHASE, SLOPE_PHASE_FREQ };

// Active level for `high` cycles from `start` + k * `period`.
struct wave {
	int64_t start;
	int64_t period;
	int64_t high;
	int active;
};

// One planned line of a channel: a `pwm` (its target) or an edge.
struct step {
	int64_t cycle;
	int is_pwm;
	int level;
};

struct pwm_channel {
	const char *name; // `channel` of the protocol message
	int pin;          // index in pins[]
	int com_shift;    // COMnx1..0 in TCCRnA
	int ocr_addr;     // low byte
	unsigned ocr;     // as written last (both bytes)
	struct wave cur;  // valid with `on`
	int on;           // `cur` runs on the pin
	int owned;        // the edges of simavr are dropped (also: stopped PWM)
	struct wave target; // valid with `has_target`: planned or running
	int has_target;
	struct step steps[3];
	int n_steps;
	int64_t next_edge; // edge mode: next edge of `cur`, 0: none
	int noticed; // EMU035 was written
};

struct pwm_timer {
	int tccra, tccrb, tcnt;
	int icr;  // low byte, 0: 8 bit timer
	int assr; // register with AS2, 0: none
	unsigned mode, cs;
	enum slope slope;
	int64_t div; // CPU cycles per timer tick, 0: stopped or not modelled
	int64_t top;
	int64_t base; // cycle of a BOTTOM; later than now: first one with `top`
	struct pwm_channel ch[2];
};

#define PIN_PB1 1
#define PIN_PB2 2
#define PIN_PB3 3
#define PIN_PD3 15
#define PIN_PD5 17
#define PIN_PD6 18
#define AS2_BIT 5

static struct pwm_timer pwm_timers[] = {
	{.tccra = 0x44, .tccrb = 0x45, .tcnt = 0x46,
	 .ch = {{.name = "timer0_a", .pin = PIN_PD6, .com_shift = 6, .ocr_addr = 0x47},
		{.name = "timer0_b", .pin = PIN_PD5, .com_shift = 4, .ocr_addr = 0x48}}},
	{.tccra = 0x80, .tccrb = 0x81, .tcnt = 0x84, .icr = 0x86,
	 .ch = {{.name = "timer1_a", .pin = PIN_PB1, .com_shift = 6, .ocr_addr = 0x88},
		{.name = "timer1_b", .pin = PIN_PB2, .com_shift = 4, .ocr_addr = 0x8A}}},
	{.tccra = 0xB0, .tccrb = 0xB1, .tcnt = 0xB2, .assr = 0xB6,
	 .ch = {{.name = "timer2_a", .pin = PIN_PB3, .com_shift = 6, .ocr_addr = 0xB3},
		{.name = "timer2_b", .pin = PIN_PD3, .com_shift = 4, .ocr_addr = 0xB4}}},
};
#define N_TIMERS (int)(sizeof pwm_timers / sizeof pwm_timers[0])

static int pwm_reported;       // command `pwm`
static uint64_t notice_edges;  // command `notice`, 0: off
static uint64_t run_until;     // horizon of the current `run`

static int64_t now_cycle(void)
{
	return (int64_t)avr->cycle;
}

static unsigned reg16(int low)
{
	return avr->data[low] | ((unsigned)avr->data[low + 1] << 8);
}

static int pin_driven(const struct pin *p)
{
	return (avr->data[p->ddr] >> p->bit) & 1;
}

static int wave_constant(const struct wave *w)
{
	return w->high == 0 || w->high == w->period;
}

static int wave_level(const struct wave *w, int64_t at)
{
	return (at - w->start) % w->period < w->high ? w->active : !w->active;
}

// Does `w` change its level after `from` and before `to`?
static int wave_toggles(const struct wave *w, int64_t from, int64_t to)
{
	if (wave_constant(w))
		return 0;
	int64_t phase = (from - w->start) % w->period;
	return from + (phase < w->high ? w->high : w->period) - phase < to;
}

static int same_shape(const struct wave *a, const struct wave *b)
{
	return a->period == b->period && a->high == b->high && a->active == b->active;
}

static int64_t timer_period(const struct pwm_timer *t)
{
	return t->div * (t->slope == SLOPE_FAST ? t->top + 1 : 2 * t->top);
}

// First BOTTOM after `at`.
static int64_t next_bottom(const struct pwm_timer *t, int64_t at)
{
	if (t->base > at)
		return t->base;
	int64_t period = timer_period(t);
	return t->base + ((at - t->base) / period + 1) * period;
}

// Counting mode and TOP from the WGM bits; SLOPE_NONE: no PWM mode.
static void timer_mode(const struct pwm_timer *t, unsigned mode, enum slope *slope, int64_t *top)
{
	*slope = SLOPE_NONE;
	*top = 0;
	if (!t->icr) {
		if (mode & 1)
			*slope = mode & 2 ? SLOPE_FAST : SLOPE_PHASE;
		*top = mode & 4 ? t->ch[0].ocr : 0xff;
		return;
	}
	switch (mode) {
	case 1: case 2: case 3:
		*slope = SLOPE_PHASE;
		*top = (0x100 << (mode - 1)) - 1;
		break;
	case 5: case 6: case 7:
		*slope = SLOPE_FAST;
		*top = (0x100 << (mode - 5)) - 1;
		break;
	case 8: case 9:
		*slope = SLOPE_PHASE_FREQ;
		break;
	case 10: case 11:
		*slope = SLOPE_PHASE;
		break;
	case 14: case 15:
		*slope = SLOPE_FAST;
		break;
	}
	if (mode >= 8)
		*top = mode & 1 ? t->ch[0].ocr : reg16(t->icr);
}

// CPU cycles per tick; 0: stopped, or clocked from outside (not modelled).
static int64_t timer_div(const struct pwm_timer *t, unsigned cs)
{
	static const int normal[8] = {0, 1, 8, 64, 256, 1024, 0, 0};
	static const int timer2[8] = {0, 1, 8, 32, 64, 128, 256, 1024};
	if (!t->assr)
		return normal[cs];
	return avr->data[t->assr] & (1 << AS2_BIT) ? 0 : timer2[cs];
}

// One line per pin: edge by edge makes this horizon long (R4).
static void notice(struct pwm_channel *c)
{
	int64_t left = (int64_t)run_until - now_cycle();
	if (pwm_reported || !notice_edges || c->noticed || !c->on || left <= 0 ||
	    wave_constant(&c->cur))
		return;
	uint64_t edges = (uint64_t)(2 * left / c->cur.period);
	if (edges <= notice_edges)
		return;
	c->noticed = 1;
	say("note EMU035 pin %s sends PWM edge by edge (%.10g Hz, about %" PRIu64
	    " edges in this horizon); the engine capability 'pwm' would be faster",
	    pins[c->pin].name, (double)FREQUENCY / (double)c->cur.period, edges);
}

static void notice_all(void)
{
	for (int i = 0; i < 2 * N_TIMERS; i++)
		notice(&pwm_timers[i / 2].ch[i % 2]);
}

// Also takes `level` back to the last edge that stays.
static void drop_edges_from(struct pin *p, int64_t cycle)
{
	int kept = 0;
	p->level = p->reported;
	for (int i = 0; i < n_events; i++) {
		int own = events[i].kind == EV_EDGE && !strcmp(events[i].pin, p->name);
		if (own && (int64_t)events[i].cycle >= cycle)
			continue;
		if (own)
			p->level = events[i].level;
		events[kept++] = events[i];
	}
	n_events = kept;
}

static void push_edge(struct pin *p, int64_t cycle, int level)
{
	struct event e = {.cycle = (uint64_t)cycle, .kind = EV_EDGE, .level = level};
	p->level = level;
	memcpy(e.pin, p->name, sizeof e.pin);
	push_event(e);
}

// First change of `w` after `at` (at >= w->start), 0: none.
static int64_t wave_next(const struct wave *w, int64_t at)
{
	if (wave_constant(w))
		return 0;
	int64_t phase = (at - w->start) % w->period;
	return at - phase + (phase < w->high ? w->high : w->period);
}

// Edge mode: an edge only if the level changes.
static void push_change(struct pin *p, int64_t cycle, int level)
{
	if (level != p->level)
		push_edge(p, cycle, level);
}

// Edge mode: the next edge of the running PWM.
static void take_wave_edge(struct pwm_channel *c)
{
	int64_t at = c->next_edge;
	push_change(&pins[c->pin], at, wave_level(&c->cur, at));
	c->next_edge = wave_next(&c->cur, at);
}

static void take_step(struct pwm_channel *c)
{
	struct pin *p = &pins[c->pin];
	struct step s = c->steps[0];
	memmove(c->steps, c->steps + 1, sizeof c->steps - sizeof c->steps[0]);
	c->n_steps--;
	if (!s.is_pwm) {
		c->on = 0;
		c->next_edge = 0;
		if (pwm_reported)
			push_edge(p, s.cycle, s.level);
		else
			push_change(p, s.cycle, s.level);
		return;
	}
	// simavr may have set the pin at the same cycle already.
	drop_edges_from(p, s.cycle);
	c->cur = c->target;
	c->on = c->owned = 1;
	if (!pwm_reported) {
		push_change(p, s.cycle, wave_level(&c->cur, s.cycle));
		c->next_edge = wave_next(&c->cur, s.cycle);
		notice(c);
		return;
	}
	struct event e = {.cycle = (uint64_t)s.cycle, .kind = EV_PWM, .channel = c->name,
			  .period = (uint64_t)c->cur.period, .high = (uint64_t)c->cur.high,
			  .level = c->cur.active};
	memcpy(e.pin, p->name, sizeof e.pin);
	push_event(e);
}

// Takes every step that is due; returns the cycle of the next one, 0: none.
static int64_t take_due(void)
{
	int64_t next = 0;
	for (int i = 0; i < 2 * N_TIMERS; i++) {
		struct pwm_channel *c = &pwm_timers[i / 2].ch[i % 2];
		// In cycle order; a step wins over an edge of the same cycle.
		for (;;) {
			int64_t step = c->n_steps ? c->steps[0].cycle : 0;
			int64_t edge = c->on ? c->next_edge : 0;
			if (step && step <= now_cycle() && (!edge || step <= edge))
				take_step(c);
			else if (edge && edge <= now_cycle())
				take_wave_edge(c);
			else
				break;
		}
		int64_t due[2] = {c->n_steps ? c->steps[0].cycle : 0, c->on ? c->next_edge : 0};
		for (int k = 0; k < 2; k++)
			if (due[k] && (!next || due[k] < next))
				next = due[k];
	}
	return next;
}

static avr_cycle_count_t pwm_due(avr_t *a, avr_cycle_count_t when, void *param)
{
	(void)a;
	(void)when;
	(void)param;
	return (avr_cycle_count_t)take_due();
}

static void add_step(struct pwm_channel *c, int64_t cycle, int is_pwm, int level)
{
	c->steps[c->n_steps++] = (struct step){cycle, is_pwm, level};
}

// The PWM of the channel ends now: edge with the level the pin keeps.
// `connected`: the pin stays at the compare output. `stopped`: in a PWM mode,
// only without clock; PORTx still does not reach the pin.
static void end_wave(struct pwm_channel *c, int connected, int stopped)
{
	struct pin *p = &pins[c->pin];
	int64_t now = now_cycle();
	int was_on = c->on;
	int was_owned = c->owned;
	c->n_steps = c->has_target = c->on = 0;
	c->next_edge = 0;
	c->owned = was_owned && stopped;
	if (!was_owned)
		return;
	int level;
	if (!connected)
		level = (avr->data[p->ddr + 1] >> p->bit) & 1; // PORTx
	else
		level = was_on ? wave_level(&c->cur, now) : p->level;
	if ((pwm_reported && was_on) || level != p->level)
		push_edge(p, now, level);
}

// Plans the lines that change the pin to the registers of now. `from`: cycle
// from which the new values count (OCRnx and TOP are double buffered).
static void plan(struct pwm_timer *t, struct pwm_channel *c, int64_t from, int restarted)
{
	struct pin *p = &pins[c->pin];
	unsigned com = (avr->data[t->tccra] >> c->com_shift) & 3;
	if (t->slope == SLOPE_NONE || !t->div || !t->top || com < 2 || !pin_driven(p)) {
		int connected = com != 0 && pin_driven(p);
		end_wave(c, connected, connected && com >= 2 && t->slope != SLOPE_NONE);
		return;
	}
	int dual = t->slope != SLOPE_FAST;
	struct wave w = {.period = timer_period(t), .active = com == 2};
	int64_t ocr = c->ocr < t->top ? c->ocr : t->top;
	w.high = dual ? 2 * ocr * t->div : (ocr + 1) * t->div;
	// Another register of the timer: the plan stays.
	if (!restarted && c->has_target && same_shape(&w, &c->target))
		return;

	// BOTTOM at or before `from`, first full period (`start`) and the end
	// of the active time that began before it (`end`).
	int64_t bottom = t->base + (from - t->base) / w.period * w.period;
	int64_t start, end;
	if (!dual) {
		start = from == bottom ? from : bottom + w.period;
		end = bottom + w.high;
	} else if (wave_constant(&w)) {
		start = end = from;
	} else {
		start = bottom + w.period - w.high / 2;
		end = bottom + w.high / 2;
		if (from > start) {
			start += w.period;
			end += w.period;
		}
	}
	w.start = start;
	c->target = w;
	c->has_target = 1;
	c->n_steps = 0;
	if (c->on && same_shape(&w, &c->cur) && (start - c->cur.start) % w.period == 0)
		return; // a planned change was taken back
	if ((c->on || dual) && !c->owned) {
		// simavr set the pin on this write already.
		drop_edges_from(p, now_cycle());
		c->owned = 1;
	}
	int level = c->on ? wave_level(&c->cur, from) : p->level;
	if (c->on && wave_toggles(&c->cur, from, start))
		add_step(c, from, 0, level);
	if ((c->on || c->owned || dual) && level == w.active && end > from && end < start)
		add_step(c, end, 0, !w.active);
	add_step(c, start, 1, 0);
}

// After a write of `addr`, a register of the timer or DDRx.
static void update_timer(struct pwm_timer *t, int addr)
{
	int64_t now = now_cycle();
	unsigned a = avr->data[t->tccra];
	unsigned b = avr->data[t->tccrb];
	unsigned mode = (a & 3) | ((b >> 3) & (t->icr ? 3 : 1)) << 2;
	unsigned cs = b & 7;
	int64_t div = timer_div(t, cs);
	for (int i = 0; i < 2; i++)
		if (addr == t->ch[i].ocr_addr)
			t->ch[i].ocr = t->icr ? reg16(addr) : avr->data[addr];
	enum slope slope;
	int64_t top;
	timer_mode(t, mode, &slope, &top);

	int restarted = mode != t->mode || cs != t->cs || div != t->div;
	int running = t->slope != SLOPE_NONE && t->div && t->top;
	int64_t latch = now;
	if (restarted) {
		// As simavr: a new mode or clock starts the counter at 0.
		t->base = now;
	} else if (running && addr == t->tcnt) {
		int64_t count = t->icr ? reg16(addr) : avr->data[addr];
		t->base = now - (count <= top ? count : 0) * div;
		restarted = 1;
	} else if (running && top != t->top) {
		// From the next BOTTOM on. ICR1 is not double buffered in the
		// chip: there the current period may change already.
		t->base = latch = next_bottom(t, now);
	} else if (running && (addr == t->ch[0].ocr_addr || addr == t->ch[1].ocr_addr)) {
		latch = next_bottom(t, now);
		if (t->slope == SLOPE_PHASE && t->base <= now) {
			// Phase correct: OCRnx is taken at TOP.
			int64_t half = t->top * t->div;
			latch = latch - half > now ? latch - half : latch + half;
		}
	} else if (running && t->base > now) {
		latch = t->base;
	} else if (!running) {
		t->base = now;
	}
	t->mode = mode;
	t->cs = cs;
	t->slope = slope;
	t->div = div;
	t->top = top;
	for (int i = 0; i < 2; i++) {
		struct pwm_channel *c = &t->ch[i];
		// A pin without a running PWM takes the new values at once.
		int64_t from = c->on || t->base > now ? latch : now;
		plan(t, c, from, restarted);
	}
}

static void arm_pwm(void)
{
	avr_cycle_timer_cancel(avr, pwm_due, NULL);
	int64_t next = take_due();
	if (next)
		avr_cycle_timer_register(avr, (avr_cycle_count_t)(next - now_cycle()), pwm_due,
					 NULL);
}

struct pwm_hook {
	struct pwm_timer *timer; // NULL: DDRx
	int addr;
};

static void timer_written(struct avr_irq_t *irq, uint32_t value, void *param)
{
	(void)irq;
	(void)value;
	struct pwm_hook *h = param;
	take_due();
	for (int i = 0; i < N_TIMERS; i++)
		if (!h->timer || h->timer == &pwm_timers[i])
			update_timer(&pwm_timers[i], h->addr);
	arm_pwm();
}

static void (*core_reset)(struct avr_t *avr);

// Watchdog reset: simavr cleared the registers and its cycle timers.
static void pwm_reset(struct avr_t *a)
{
	for (int i = 0; i < N_TIMERS; i++) {
		struct pwm_timer *t = &pwm_timers[i];
		t->mode = t->cs = 0;
		t->slope = SLOPE_NONE;
		t->div = t->top = t->base = 0;
		for (int k = 0; k < 2; k++) {
			t->ch[k].ocr = 0;
			end_wave(&t->ch[k], 0, 0);
		}
	}
	if (core_reset)
		core_reset(a);
}

static void hook_register(struct pwm_timer *t, int addr)
{
	static struct pwm_hook hooks[32];
	static int n;
	hooks[n] = (struct pwm_hook){t, addr};
	avr_irq_register_notify(avr_iomem_getirq(avr, (avr_io_addr_t)addr, NULL, AVR_IOMEM_IRQ_ALL),
				timer_written, &hooks[n]);
	n++;
}

static void watch_timers(void)
{
	for (int i = 0; i < N_TIMERS; i++) {
		struct pwm_timer *t = &pwm_timers[i];
		// 16 bit registers: avr-gcc writes the low byte last, it counts.
		int addrs[] = {t->tccra, t->tccrb, t->tcnt, t->ch[0].ocr_addr, t->ch[1].ocr_addr,
			       t->icr, t->assr};
		for (int k = 0; k < (int)(sizeof addrs / sizeof addrs[0]); k++)
			if (addrs[k])
				hook_register(t, addrs[k]);
	}
	hook_register(NULL, DDRB);
	hook_register(NULL, DDRD);
	core_reset = avr->reset;
	avr->reset = pwm_reset;
}

// The pin is driven by a reported PWM: simavr's edges do not count.
static int pwm_owns(const struct pin *p)
{
	for (int i = 0; i < 2 * N_TIMERS; i++) {
		const struct pwm_channel *c = &pwm_timers[i / 2].ch[i % 2];
		if (c->owned && &pins[c->pin] == p)
			return 1;
	}
	return 0;
}

static void pin_changed(struct avr_irq_t *irq, uint32_t value, void *param)
{
	(void)irq;
	struct pin *p = param;
	int level = value & 1;
	// Only a driven pin (DDR bit set) is an output.
	if (!(avr->data[p->ddr] & (1 << p->bit)))
		return;
	if (level == p->level || pwm_owns(p))
		return;
	push_edge(p, now_cycle(), level);
}

// ---------------------------------------------------------------- UART

static uint64_t tx_free; // first cycle the transmitter is free again

static unsigned uart_cycles_per_bit(void)
{
	unsigned ubrr = avr->data[UBRR0L] | ((avr->data[UBRR0H] & 0x0f) << 8);
	unsigned per_bit = (ubrr + 1) * 8;
	if (!(avr->data[UCSR0A] & (1 << U2X0)))
		per_bit *= 2;
	return per_bit;
}

// Frame settings in UCSR0C: data bits 5 to 8, parity mode UPM0 (0 none,
// 1 reserved, taken as none, 2 even, 3 odd), stop bits 1 or 2.
struct uart_frame {
	unsigned data;
	unsigned upm;
	unsigned stop;
};

static struct uart_frame uart_frame(void)
{
	uint8_t c = avr->data[UCSR0C];
	return (struct uart_frame){
		.data = 5 + ((c >> 1) & 3),
		.upm = (c >> 4) & 3,
		.stop = (c & (1 << 3)) ? 2 : 1,
	};
}

static void uart_format(struct uart_frame f, char out[4])
{
	out[0] = (char)('0' + f.data);
	out[1] = f.upm == 2 ? 'E' : f.upm == 3 ? 'O' : 'N';
	out[2] = (char)('0' + f.stop);
	out[3] = 0;
}

static unsigned uart_bits_per_frame(struct uart_frame f)
{
	// Reserved UPM0 = 01 is no parity, as in uart_format (emu#031).
	unsigned parity = f.upm >= 2 ? 1 : 0;
	return 1 + f.data + parity + f.stop;
}

// simavr 1.7 counts a parity bit in every frame (avr_uart_baud_write:
// 1 + data + 1 + stop bits), so with parity `N` its receiver and transmitter
// are one bit per byte slow. Back-to-back input then fills its RX FIFO and
// bytes are lost (emu#042). The bridge sets simavr's frame time to the real
// one before each input and each output byte; simavr recomputes it only when
// the firmware writes UBRR0L.
// Accessors of simavr's RX FIFO type (declared in avr_uart.h).
DEFINE_FIFO(uint16_t, uart_fifo);

static avr_uart_t *uart0(void)
{
	static avr_uart_t *found;
	for (avr_io_t *io = avr->io_port; io && !found; io = io->next)
		if (!strcmp(io->kind, "uart") && ((avr_uart_t *)io)->name == '0')
			found = (avr_uart_t *)io;
	return found;
}

static void uart_frame_time(void)
{
	avr_uart_t *u = uart0();
	if (u)
		u->cycles_per_byte = uart_cycles_per_bit() * uart_bits_per_frame(uart_frame());
}

static void uart_out(struct avr_irq_t *irq, uint32_t value, void *param)
{
	(void)irq;
	(void)param;
	uart_frame_time();
	unsigned per_bit = uart_cycles_per_bit();
	struct uart_frame f = uart_frame();
	uint64_t start = avr->cycle > tx_free ? avr->cycle : tx_free;
	tx_free = start + (uint64_t)per_bit * uart_bits_per_frame(f);
	struct event e = {.cycle = start, .kind = EV_UART, .cycles_per_bit = per_bit,
			  .byte = value & 0xff};
	uart_format(f, e.format);
	memcpy(e.pin, "PD1", sizeof e.pin);
	push_event(e);
}

// Pending inputs from the engine. simavr 1.7 has only MAX_CYCLE_TIMERS (64)
// timer slots, shared with the firmware's peripherals; one timer per input
// would lose inputs and stall the peripherals when the pool is full (emu#030).
// So each kind keeps its own queue sorted by cycle and holds at most one
// simavr timer, armed for the earliest entry.

struct input {
	uint64_t cycle; // cycle of the engine (for `discard`)
	uint64_t when;  // cycle it is applied: cycle, or the add cycle if in the past
	int pin;        // index in pins[] (levels only)
	unsigned value; // byte or level
};

#define MAX_INPUTS 4096

struct input_queue {
	struct input items[MAX_INPUTS];
	int n;
	int armed;           // our simavr timer is registered
	uint64_t armed_when; // ... for this cycle
	void (*apply)(const struct input *in);
	const char *full;    // EMU015 text when MAX_INPUTS are pending
};

static void apply_uart(const struct input *in)
{
	if (!(avr->data[UCSR0B] & (1 << RXEN0))) {
		say("log EMU013 UART RX byte 0x%02x dropped, receiver disabled", in->value);
		return;
	}
	uart_frame_time();
	// Full RX FIFO: simavr sets DOR and drops the byte (emu#042).
	avr_uart_t *u = uart0();
	if (u && uart_fifo_isfull(&u->input))
		say("log EMU033 UART RX byte 0x%02x lost, receiver overrun", in->value);
	avr_raise_irq(avr_io_getirq(avr, AVR_IOCTL_UART_GETIRQ('0'), UART_IRQ_INPUT), in->value);
}

static void apply_level(const struct input *in)
{
	struct pin *p = &pins[in->pin];
	avr_raise_irq(avr_io_getirq(avr, AVR_IOCTL_IOPORT_GETIRQ(p->port), p->bit), in->value);
}

static struct input_queue uart_queue = {.apply = apply_uart, .full = "too many pending UART bytes"};
static struct input_queue level_queue = {.apply = apply_level,
					 .full = "too many pending input levels"};

static avr_cycle_count_t input_due(avr_t *a, avr_cycle_count_t when, void *param);

// Registers the queue's timer for its first entry (cancels it when empty).
// Unchanged first entry: the timer stays as it is.
static void arm(struct input_queue *q)
{
	if (q->n == 0) {
		if (q->armed)
			avr_cycle_timer_cancel(avr, input_due, q);
		q->armed = 0;
		return;
	}
	uint64_t when = q->items[0].when;
	if (q->armed && q->armed_when == when)
		return;
	// simavr adds the current cycle to the delay. Inside input_due the
	// next entry may already be due (when < cycle): the unsigned delay
	// wraps and simavr's sum is `when` again, so the timer sits at its
	// cycle among the other due timers, as one timer per input did.
	avr_cycle_timer_register(avr, (avr_cycle_count_t)(when - avr->cycle), input_due, q);
	q->armed = 1;
	q->armed_when = when;
}

// Timer of a queue: applies every entry of the first cycle in arrival
// order, then arms the timer for the next one.
static avr_cycle_count_t input_due(avr_t *a, avr_cycle_count_t when, void *param)
{
	(void)a;
	(void)when;
	struct input_queue *q = param;
	q->armed = 0;
	if (q->n == 0)
		return 0;
	uint64_t at = q->items[0].when;
	int n = 0;
	while (n < q->n && q->items[n].when == at)
		q->apply(&q->items[n++]);
	memmove(q->items, q->items + n, (size_t)(q->n - n) * sizeof q->items[0]);
	q->n -= n;
	arm(q);
	return 0;
}

static void add_pending(struct input_queue *q, uint64_t cycle, int pin, unsigned value)
{
	if (q->n == MAX_INPUTS)
		fatal("EMU015", "%s", q->full);
	// An input in the past or now is applied at once (at the current cycle).
	struct input in = {.cycle = cycle, .when = cycle > avr->cycle ? cycle : avr->cycle,
			   .pin = pin, .value = value};
	// Sorted by `when`, stable: same cycle keeps the arrival order.
	int i = q->n;
	while (i > 0 && q->items[i - 1].when > in.when) {
		q->items[i] = q->items[i - 1];
		i--;
	}
	q->items[i] = in;
	q->n++;
	arm(q);
}

static void add_input(uint64_t cycle, unsigned byte)
{
	add_pending(&uart_queue, cycle, 0, byte);
}

static void add_level(uint64_t cycle, const char *name, int level)
{
	int index = -1;
	for (int i = 0; i < N_PINS; i++)
		if (!strcmp(pins[i].name, name)) {
			index = i;
			break;
		}
	if (index < 0)
		fatal("EMU015", "unknown pin '%s'", name);
	add_pending(&level_queue, cycle, index, (unsigned)level);
}

// Drops the entries after `after` (engine cycle); the rest keep their order.
static void discard_queue(struct input_queue *q, uint64_t after)
{
	int kept = 0;
	for (int i = 0; i < q->n; i++)
		if (q->items[i].cycle <= after)
			q->items[kept++] = q->items[i];
	q->n = kept;
	arm(q);
}

static void discard_inputs(uint64_t after)
{
	discard_queue(&uart_queue, after);
	discard_queue(&level_queue, after);
}

// ---------------------------------------------------------------- ADC

static int adc_mapped[8];

static void adc_trigger(struct avr_irq_t *irq, uint32_t value, void *param)
{
	(void)irq;
	(void)param;
	union {
		avr_adc_mux_t mux;
		uint32_t v;
	} e = {.v = value};
	if (e.mux.kind != ADC_MUX_SINGLE)
		return;
	unsigned channel = e.mux.src;
	if (channel > 5 || !adc_mapped[channel])
		fatal("EMU012", "ADC channel %u has no mapped node", channel);
	say("sample %" PRIu64 " PC%u", (uint64_t)avr->cycle, channel);
	char line[256];
	if (!read_line(line, sizeof line))
		exit(0);
	long millivolts;
	if (sscanf(line, "value %ld", &millivolts) != 1)
		fatal("EMU015", "expected 'value', got '%s'", line);
	if (millivolts < 0)
		millivolts = 0;
	avr_raise_irq(avr_io_getirq(avr, AVR_IOCTL_ADC_GETIRQ, ADC_IRQ_ADC0 + channel),
		      (uint32_t)millivolts);
}

// ---------------------------------------------------------------- firmware

// Device name of an avr-gcc ELF from the note `.note.gnu.avr.deviceinfo`.
// Empty when the note is missing.
// Returns 0, or -1 if the device name runs to the section end without NUL.
static int elf_device(const char *path, char *name, size_t size)
{
	int bad = 0;
	name[0] = 0;
	int fd = open(path, O_RDONLY);
	if (fd < 0)
		return 0;
	elf_version(EV_CURRENT);
	Elf *elf = elf_begin(fd, ELF_C_READ, NULL);
	size_t shstrndx;
	if (elf && elf_getshdrstrndx(elf, &shstrndx) == 0) {
		Elf_Scn *scn = NULL;
		while ((scn = elf_nextscn(elf, scn))) {
			GElf_Shdr shdr;
			gelf_getshdr(scn, &shdr);
			const char *sname = elf_strptr(elf, shstrndx, shdr.sh_name);
			if (!sname || strcmp(sname, ".note.gnu.avr.deviceinfo"))
				continue;
			Elf_Data *data = elf_getdata(scn, NULL);
			if (!data || data->d_size < 12)
				break;
			const uint8_t *b = data->d_buf;
			uint32_t namesz, descsz;
			memcpy(&namesz, b, 4);
			memcpy(&descsz, b + 4, 4);
			size_t desc = 12 + ((namesz + 3) & ~3u);
			// Descriptor (avr-libc crt): 6 words flash/sram/eeprom
			// start and size, string table length, offset of the
			// device name in the string table, string table.
			if (desc + 32 > data->d_size || descsz < 32)
				break;
			uint32_t offset;
			memcpy(&offset, b + desc + 28, 4);
			size_t start = desc + 32 + (size_t)offset;
			if (start < data->d_size) {
				// Bounded by the section end: no read past d_buf.
				const char *text = (const char *)b + start;
				const char *end = memchr(text, 0, data->d_size - start);
				if (!end) {
					bad = -1;
					break;
				}
				snprintf(name, size, "%.*s", (int)(end - text), text);
				for (char *c = name; *c; c++)
					*c = (char)tolower((unsigned char)*c);
			}
			break;
		}
	}
	if (elf)
		elf_end(elf);
	close(fd);
	return bad;
}

static void not_valid(void)
{
	fatal("EMU011", "firmware '%s' not found or not a valid AVR image", firmware_path);
}

static void load_firmware(void)
{
	FILE *f = fopen(firmware_path, "rb");
	if (!f)
		not_valid();
	unsigned char magic[4] = {0};
	size_t got = fread(magic, 1, 4, f);
	fclose(f);
	if (got == 4 && !memcmp(magic, "\x7f" "ELF", 4)) {
		char device[64];
		if (elf_device(firmware_path, device, sizeof device))
			not_valid();
		if (device[0] && strcmp(device, MCU))
			fatal("EMU011", "firmware '%s' is not for " MCU, firmware_path);
		elf_firmware_t fw;
		memset(&fw, 0, sizeof fw);
		if (elf_read_firmware(firmware_path, &fw) != 0 || !fw.flash || !fw.flashsize)
			not_valid();
		if (fw.mmcu[0] && strcmp(fw.mmcu, MCU))
			fatal("EMU011", "firmware '%s' is not for " MCU, firmware_path);
		fw.frequency = FREQUENCY;
		avr_load_firmware(avr, &fw);
		return;
	}
	if (got < 1 || magic[0] != ':')
		not_valid();
	ihex_chunk_p chunks = NULL;
	int count = read_ihex_chunks(firmware_path, &chunks);
	if (count <= 0)
		not_valid();
	int flash = 0;
	for (int i = 0; i < count; i++) {
		// Flash only; other segments (EEPROM at 0x810000) are ignored.
		if (chunks[i].baseaddr < 0x810000 && chunks[i].size) {
			if (chunks[i].baseaddr + chunks[i].size > avr->flashend + 1u)
				not_valid();
			avr_loadcode(avr, chunks[i].data, chunks[i].size, chunks[i].baseaddr);
			flash = 1;
		}
	}
	free_ihex_chunks(chunks);
	if (!flash)
		not_valid();
}

// ---------------------------------------------------------------- run

static int stop_reached;

static avr_cycle_count_t stop_timer(avr_t *a, avr_cycle_count_t when, void *param)
{
	(void)a;
	(void)when;
	(void)param;
	stop_reached = 1;
	return 0;
}

// Reports every event at the first event cycle if it is <= until.
static int report_first(uint64_t until)
{
	if (n_events == 0 || events[0].cycle > until)
		return 0;
	uint64_t at = events[0].cycle;
	int n = 0;
	while (n < n_events && events[n].cycle == at) {
		struct event *e = &events[n];
		if (e->kind == EV_EDGE) {
			say("edge %" PRIu64 " %s %d", e->cycle, e->pin, e->level);
			for (int i = 0; i < N_PINS; i++)
				if (!strcmp(pins[i].name, e->pin))
					pins[i].reported = e->level;
		}
		else if (e->kind == EV_PWM)
			say("pwm %" PRIu64 " %s %s %" PRIu64 " %" PRIu64 " %d", e->cycle,
			    e->channel, e->pin, e->period * CYCLE_PS, e->high * CYCLE_PS,
			    e->level);
		else if (e->kind == EV_POWER)
			say("power %" PRIu64 " cpu %s %u", e->cycle, e->state, e->hz);
		else
			say("uart %" PRIu64 " %s %u %s %u", e->cycle, e->pin, e->cycles_per_bit,
			    e->format, e->byte);
		n++;
	}
	memmove(events, events + n, (size_t)(n_events - n) * sizeof events[0]);
	n_events -= n;
	say("stopped %" PRIu64 " event", at);
	return 1;
}

static void run(uint64_t until)
{
	run_until = until;
	notice_all();
	if (report_first(until))
		return;
	if (avr->cycle < until) {
		stop_reached = 0;
		avr_cycle_timer_register(avr, until - avr->cycle, stop_timer, NULL);
		// Stop when an event is due (start bit of a queued UART byte may
		// lie in the future) or the horizon is reached.
		while (avr->cycle < until && !(n_events && events[0].cycle <= avr->cycle)) {
			uint64_t before = avr->cycle;
			int state = avr_run(avr);
			if (asleep && state == cpu_Running) {
				// An interrupt of a timer at `before` woke the CPU.
				asleep = 0;
				push_power(before, "active", FREQUENCY);
			}
			if (state == cpu_Done && !asleep) {
				// SLEEP with interrupts off: asleep for good.
				asleep = 1;
				push_power(before, sleep_state(), 0);
			}
			if (state == cpu_Done || state == cpu_Crashed) {
				// Sleep with interrupts off or a crash: the CPU stays
				// halted, time still advances to the horizon.
				avr->cycle = until;
				break;
			}
		}
		avr_cycle_timer_cancel(avr, stop_timer, NULL);
	}
	if (report_first(until))
		return;
	say("stopped %" PRIu64 " horizon", until);
}

// ---------------------------------------------------------------- main

int main(int argc, char **argv)
{
	if (argc != 2) {
		fprintf(stderr, "usage: lohuwika-emu-simavr <firmware.hex|firmware.elf>\n");
		return 2;
	}
	firmware_path = argv[1];
	avr_global_logger_set(quiet_logger);
	avr = avr_make_mcu_by_name(MCU);
	if (!avr)
		fatal("EMU009", "simavr has no core '" MCU "'");
	avr_init(avr);
	avr->frequency = FREQUENCY;
	avr->vcc = AVCC_MV;
	avr->avcc = AVCC_MV;
	avr->aref = AVCC_MV;
	avr->sleep = exact_sleep;
	avr->log = LOG_ERROR;
	load_firmware();
	avr->frequency = FREQUENCY;

	for (int i = 0; i < N_PINS; i++) {
		char port = pins[i].port;
		avr_irq_register_notify(avr_io_getirq(avr, AVR_IOCTL_IOPORT_GETIRQ(port), pins[i].bit),
					pin_changed, &pins[i]);
	}
	watch_timers();
	// No console copy of UART lines (stdout is the line protocol) and no
	// host sleep while the firmware polls the UART status.
	uint32_t flags = 0;
	avr_ioctl(avr, AVR_IOCTL_UART_GET_FLAGS('0'), &flags);
	flags &= ~(uint32_t)(AVR_UART_FLAG_STDIO | AVR_UART_FLAG_POLL_SLEEP);
	avr_ioctl(avr, AVR_IOCTL_UART_SET_FLAGS('0'), &flags);
	avr_irq_register_notify(avr_io_getirq(avr, AVR_IOCTL_UART_GETIRQ('0'), UART_IRQ_OUTPUT),
				uart_out, NULL);
	avr_irq_register_notify(avr_io_getirq(avr, AVR_IOCTL_ADC_GETIRQ, ADC_IRQ_OUT_TRIGGER),
				adc_trigger, NULL);
	say("ready");

	char line[256];
	while (read_line(line, sizeof line)) {
		uint64_t cycle;
		unsigned value;
		char name[4];
		if (sscanf(line, "run %" SCNu64, &cycle) == 1) {
			run(cycle);
		} else if (sscanf(line, "uart %" SCNu64 " %u", &cycle, &value) == 2) {
			add_input(cycle, value & 0xff);
		} else if (sscanf(line, "pin %" SCNu64 " %3s %u", &cycle, name, &value) == 3) {
			add_level(cycle, name, value ? 1 : 0);
		} else if (sscanf(line, "discard %" SCNu64, &cycle) == 1) {
			discard_inputs(cycle);
		} else if (!strncmp(line, "adc", 3)) {
			char *p = line + 3;
			char *end;
			for (;;) {
				long ch = strtol(p, &end, 10);
				if (end == p)
					break;
				if (ch >= 0 && ch < 8)
					adc_mapped[ch] = 1;
				p = end;
			}
		} else if (!strcmp(line, "pwm")) {
			pwm_reported = 1;
		} else if (sscanf(line, "notice %" SCNu64, &notice_edges) == 1) {
			// value read
		} else if (!strcmp(line, "quit")) {
			break;
		} else {
			fatal("EMU015", "unknown command '%s'", line);
		}
	}
	return 0;
}
