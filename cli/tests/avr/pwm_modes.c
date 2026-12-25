// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// Test firmware (emu#009 R2): PWM modes one after the other. PB0 rises
// right before each start of a timer.

#include <avr/io.h>
#include <util/delay.h>

int main(void)
{
	DDRB = _BV(DDB0) | _BV(DDB1) | _BV(DDB2);
	DDRD = _BV(DDD3) | _BV(DDD6);

	// Timer1 mode 14 (fast, TOP ICR1), prescale 8: 20 ms, 1.5 ms high,
	// then 2 ms; stopped while high.
	ICR1 = 39999;
	OCR1A = 2999;
	TCCR1A = _BV(COM1A1) | _BV(WGM11);
	PORTB |= _BV(PORTB0);
	TCCR1B = _BV(WGM13) | _BV(WGM12) | _BV(CS11);
	_delay_ms(30);
	OCR1A = 3999;
	_delay_ms(11);
	TCCR1B = _BV(WGM13) | _BV(WGM12);
	PORTB &= ~_BV(PORTB0);
	_delay_ms(1);
	TCCR1A = 0;

	// Timer1 mode 1 (phase correct 8 bit), prescale 8: 510 ticks, OCR1B
	// 64, then 32 written 100 ticks after a BOTTOM.
	OCR1B = 64;
	TCCR1A = _BV(COM1B1) | _BV(WGM10);
	PORTB |= _BV(PORTB0);
	TCCR1B = _BV(CS11);
	_delay_us(255 * 4 + 50);
	OCR1B = 32;
	_delay_ms(1);
	TCCR1A = 0;
	TCCR1B = 0;
	PORTB &= ~_BV(PORTB0);

	// Timer2 fast, inverting, prescale 8: 128 us, 50 us low. Ends with the
	// pin back at PORTD (1).
	PORTD |= _BV(PORTD3);
	OCR2B = 99;
	TCCR2A = _BV(COM2B1) | _BV(COM2B0) | _BV(WGM21) | _BV(WGM20);
	PORTB |= _BV(PORTB0);
	TCCR2B = _BV(CS21);
	_delay_ms(1);
	TCCR2A = 0;
	TCCR2B = 0;

	// Timer0 CTC toggling: no PWM mode, 2 * 100 * 8 cycles.
	OCR0A = 99;
	TCCR0A = _BV(COM0A0) | _BV(WGM01);
	TCCR0B = _BV(CS01);
	for (;;)
		;
}
