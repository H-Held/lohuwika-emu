// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// Test firmware (emu#070 C2): one PWM mode of one timer, then idle sleep
// forever. Set with -D: TIMER (0, 1, 2), WGM (mode), CS (clock select),
// OCRA, OCRB, COMA, COMB (COMnx1..0) and, for Timer1, ICR. Both pins of the
// timer are outputs.

#include <avr/io.h>
#include <avr/sleep.h>
#include <avr/interrupt.h>

#if TIMER == 0
#define DDR_A DDRD
#define BIT_A DDD6
#define DDR_B DDRD
#define BIT_B DDD5
#define TCCRA TCCR0A
#define TCCRB TCCR0B
#define OCR_A OCR0A
#define OCR_B OCR0B
#define WGM_HIGH (((WGM) >> 2 & 1) << WGM02)
#elif TIMER == 1
#define DDR_A DDRB
#define BIT_A DDB1
#define DDR_B DDRB
#define BIT_B DDB2
#define TCCRA TCCR1A
#define TCCRB TCCR1B
#define OCR_A OCR1A
#define OCR_B OCR1B
#define WGM_HIGH (((WGM) >> 2 & 3) << WGM12)
#elif TIMER == 2
#define DDR_A DDRB
#define BIT_A DDB3
#define DDR_B DDRD
#define BIT_B DDD3
#define TCCRA TCCR2A
#define TCCRB TCCR2B
#define OCR_A OCR2A
#define OCR_B OCR2B
#define WGM_HIGH (((WGM) >> 2 & 1) << WGM22)
#else
#error "TIMER must be 0, 1 or 2"
#endif

int main(void)
{
	DDR_A |= _BV(BIT_A);
	DDR_B |= _BV(BIT_B);
#if TIMER == 1 && defined(ICR)
	ICR1 = ICR;
#endif
	OCR_A = OCRA;
	OCR_B = OCRB;
	TCCRA = (COMA) << 6 | (COMB) << 4 | ((WGM) & 3);
	TCCRB = WGM_HIGH | (CS);
	set_sleep_mode(SLEEP_MODE_IDLE);
	sei();
	for (;;)
		sleep_mode();
}
