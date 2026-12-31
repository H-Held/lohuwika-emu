/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * lohuwika_emu.h: C ABI between emulator device models and the lohuwika-emu
 * bridge inside the emulator (emu#006 R4). A device model (GPIO, LEDC,
 * UART, ...) registers once, then reports output changes. The bridge
 * stamps them with the virtual time and sends them to lohuwika-emu.
 *
 * Plain C99, no emulator headers: the same header serves QEMU device
 * models and the ABI test (bridge/tests/abi.rs).
 *
 * ABI rule: a change of a function or struct below needs a new
 * LOHUWIKA_EMU_ABI. The bridge refuses a model with another number:
 * "error EMU016: ABI version mismatch: device model <m>, bridge <b>".
 */

#ifndef LOHUWIKA_EMU_H
#define LOHUWIKA_EMU_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define LOHUWIKA_EMU_ABI 1

/* One device model. Static storage: the bridge keeps the pointer. */
struct lohuwika_emu_model {
	int abi;          /* LOHUWIKA_EMU_ABI the model was built with */
	const char *name; /* for messages, e.g. "esp32s3.gpio" */
};

/* Called by a UART model for a byte from lohuwika-emu (RX). */
typedef void (*lohuwika_emu_rx_fn)(void *opaque, uint8_t byte);

/*
 * Registers a model. 0: accepted. -1: ABI mismatch; the bridge has
 * reported EMU016 and the emulator must stop. A model calls nothing else
 * after -1. Models call the functions below only after 0.
 */
int lohuwika_emu_register(const struct lohuwika_emu_model *model);

/* Output level of GPIO <pin> changed to <level> (0 or 1). */
void lohuwika_emu_pin(const struct lohuwika_emu_model *model, unsigned pin, int level);

/*
 * PWM on GPIO <pin> from now on: <period_ps> > 0, 0 <= <high_ps> <=
 * <period_ps>, <active_high> 1: active = level 1. <channel>: name for
 * display ("ledc0"). The waveform holds until the next call or
 * lohuwika_emu_pin for the same pin.
 */
void lohuwika_emu_pwm(const struct lohuwika_emu_model *model, const char *channel, unsigned pin,
		    uint64_t period_ps, uint64_t high_ps, int active_high);

/*
 * Byte <byte> written to the TX FIFO of UART <uart>. <bit_ps>: one bit
 * time; <format>: like "8N1". The bridge serialises bytes: a byte starts
 * when the line is free.
 */
void lohuwika_emu_uart_tx(const struct lohuwika_emu_model *model, unsigned uart, uint8_t byte,
			uint64_t bit_ps, const char *format);

/* Where bytes for UART <uart> go. One handler per UART. */
void lohuwika_emu_uart_rx_handler(const struct lohuwika_emu_model *model, unsigned uart,
				lohuwika_emu_rx_fn handler, void *opaque);

/*
 * Pins of UART <uart> through the GPIO matrix (emu#040), from now on.
 * Added to ABI 1 without a new number, like the inputs below. A byte whose
 * start bit comes later goes out on every GPIO n with bit n of <tx_pins>
 * (none: on no pin); bytes from lohuwika-emu for GPIO <rx_pin> reach this
 * UART (-1: it listens on no pin). Without a call the bridge names the
 * UART by its number and lohuwika-emu uses its default pins.
 */
void lohuwika_emu_uart_route(const struct lohuwika_emu_model *model, unsigned uart,
			   uint64_t tx_pins, int rx_pin);

/* A UART receiver that is off dropped <byte> (log line EMU013). */
void lohuwika_emu_uart_dropped(const struct lohuwika_emu_model *model, unsigned uart, uint8_t byte);

/* Write to a register no model implements (log line EMU017, once per address). */
void lohuwika_emu_unmodelled_write(const struct lohuwika_emu_model *model, uint64_t addr);

/*
 * Inputs from lohuwika-emu (emu#023). Added to ABI 1 without a new number:
 * the functions above are unchanged, so a model built for them still works.
 *
 * <pin>: a GPIO number, or one of the pseudo pins below.
 */
#define LOHUWIKA_EMU_PIN_EN    0x10000u /* chip enable (EN, CHIP_PU) */
#define LOHUWIKA_EMU_PIN_START 0x10001u /* once at time 0, after the inputs at time 0; level 1 */

/* Input level of <pin> changed to <level> (0 or 1) at the current time. */
typedef void (*lohuwika_emu_input_fn)(void *opaque, unsigned pin, int level);

/*
 * Where engine inputs go. One handler. 0: the bridge is active and will
 * call <handler> (LOHUWIKA_EMU_PIN_START at time 0 first, then every input
 * at its time). -1: no bridge (plain emulator use); nothing will be called.
 */
int lohuwika_emu_input_handler(const struct lohuwika_emu_model *model, lohuwika_emu_input_fn handler,
			     void *opaque);

/*
 * Wi-Fi messages (emu#025). Added to ABI 1 without a new number, like the
 * inputs above. A message is opaque here: the bridge in lohuwika-emu and the
 * firmware shim give it its meaning (lohuwika-emu bridge/src/wifi/msg.rs).
 * At most LOHUWIKA_EMU_WIFI_MAX bytes.
 */
#define LOHUWIKA_EMU_WIFI_MAX 1600

/* A message from lohuwika-emu for the firmware, at the current time. */
typedef void (*lohuwika_emu_wifi_fn)(void *opaque, const uint8_t *msg, size_t len);

/* Message <msg> of <len> bytes from the firmware to lohuwika-emu, now. */
void lohuwika_emu_wifi_tx(const struct lohuwika_emu_model *model, const uint8_t *msg, size_t len);

/* Where messages from lohuwika-emu go. One handler. 0: the bridge is active;
 * -1: no bridge, nothing will be called. */
int lohuwika_emu_wifi_rx_handler(const struct lohuwika_emu_model *model, lohuwika_emu_wifi_fn handler,
			       void *opaque);

/*
 * Power state (emu#028). Added to ABI 1 without a new number, like the
 * inputs. <domain> ("cpu") changed to <state> ("idle") now; <clock_hz>:
 * clock of <domain> from now on, 0: none; <detail>: NULL or extra data
 * without spaces. Reported only when lohuwika-emu asked for it (`power 1`);
 * then it stops the run like an output.
 */
void lohuwika_emu_power(const struct lohuwika_emu_model *model, const char *domain, const char *state,
		      uint64_t clock_hz, const char *detail);

/*
 * Sleep of the chip (emu#073). Added to ABI 1 without a new number, like the
 * inputs. <state> ("light_sleep", "deep_sleep" or "active" at the wake-up,
 * without spaces) from now on. Always reported, also without `power 1`: the
 * Wi-Fi world turns the radio off. Stops the run like an output.
 */
void lohuwika_emu_sleep(const struct lohuwika_emu_model *model, const char *state);

/*
 * ADC (emu#047). Added to ABI 1 without a new number, like the inputs above.
 * Voltage of GPIO <pin> now, in uV, into <microvolts>: the emulator waits for
 * the engine's answer, no virtual time passes. <unit> (1, 2) and <channel>
 * name the converter input in messages. 0: done. -1: no bridge,
 * <microvolts> unchanged. A pin without a mapped node is error EMU012 (the
 * emulator exits 1, does not return).
 */
int lohuwika_emu_sample(const struct lohuwika_emu_model *model, unsigned pin, unsigned unit,
		      unsigned channel, int64_t *microvolts);

/* Pins mapped as `adc` (emu#075), bit n: GPIO n. Known from the first run on
 * (time 0); 0 without a bridge. Added to ABI 1 without a new number. */
uint64_t lohuwika_emu_adc_pins(const struct lohuwika_emu_model *model);

/*
 * DAC (emu#074). The analog output of GPIO <pin> has <microvolts> from now
 * on; <on> 0: off, high impedance, <microvolts> has no meaning. Stops the
 * run like an output. Added to ABI 1 without a new number.
 */
void lohuwika_emu_dac(const struct lohuwika_emu_model *model, unsigned pin, int on,
		    int64_t microvolts);

/* Touch pads touched now (emu#074), bit n: GPIO n. 0 without a bridge.
 * Added to ABI 1 without a new number. */
uint64_t lohuwika_emu_touched(const struct lohuwika_emu_model *model);

/* Fatal error of a model: "error <code> <text>" to lohuwika-emu, the
 * emulator exits 1. Does not return when the bridge is active. */
void lohuwika_emu_fail(const struct lohuwika_emu_model *model, const char *code, const char *text);

/*
 * UART transmit FIFO (emu#052). Added to ABI 1 without a new number, like the
 * inputs above. The bridge sends the bytes of lohuwika_emu_uart_tx one after
 * the other at the line rate. The UART model shows the firmware a full FIFO
 * from these two, so a printf waits as on the chip.
 */
/* Bytes of <uart> whose start bit is still to come; 0 without a bridge. */
unsigned lohuwika_emu_uart_tx_waiting(const struct lohuwika_emu_model *model, unsigned uart);

/* 1 while a frame of <uart> is on the line, 0 when it is idle. */
int lohuwika_emu_uart_tx_busy(const struct lohuwika_emu_model *model, unsigned uart);

/* <handler> runs when a waiting byte of <uart> starts and when the line
 * becomes idle: the interrupt state of the model may have changed. */
typedef void (*lohuwika_emu_tx_fn)(void *opaque);
void lohuwika_emu_uart_tx_handler(const struct lohuwika_emu_model *model, unsigned uart,
				lohuwika_emu_tx_fn handler, void *opaque);

/*
 * Flash erase (emu#050). Added to ABI 1 without a new number, like the
 * inputs above. The SPI flash model calls it before it erases <len> bytes
 * from <offset>. The bridge counts erases per 4 KiB sector; with an
 * endurance set by lohuwika-emu (`endurance <cycles> <warn|error>`) the
 * first erase past <cycles> of a sector gives log line EMU045 (warn) or
 * error EMU046 (the emulator exits 1, does not return). Without an
 * endurance: only counted.
 */
void lohuwika_emu_flash_erase(const struct lohuwika_emu_model *model, uint64_t offset, uint64_t len);

#ifdef __cplusplus
}
#endif

#endif
