// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// Test firmware (emu#009 C10): fast PWM as examples/avr/pwm.c, OCR0A = 0
// (1 tick high), after 2.5 periods 255 (constant high).

#include <avr/io.h>
#include <util/delay.h>

int main(void)
{
	DDRD = _BV(DDD6);
	OCR0A = 0;
	TCCR0A = _BV(COM0A1) | _BV(WGM01) | _BV(WGM00);
	TCCR0B = _BV(CS01) | _BV(CS00);
	_delay_us(2560);
	OCR0A = 255;
	for (;;)
		;
}
