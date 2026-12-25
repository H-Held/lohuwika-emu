// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// i2c_wire (emu#097): command lists of the ESP32 I2C0 master written to the
// registers, with SCL on GPIO18, SDA on GPIO19 and a marker on GPIO21. The
// marker toggles once before phase 1 and once after each phase, so the
// edges of a phase lie between two marker edges. The QEMU bus of I2C0 has a
// tmp105 at 0x48 (write 0x90, read 0x91); 0x10 (0x20) has no device.
//
// 1. 100 kHz. RSTART, WRITE 0x20 0x90 0x01 (ack check off), STOP. Without
//    the fix the data byte 0x90 addressed the tmp105 and 0x01 set its
//    register pointer to the configuration register.
// 2. The same with ack check on: ACK_ERR, stop after the address.
// 3. RSTART, WRITE 0x90 (ACK), END; 100 us; WRITE with BYTE_NUM 0, STOP.
// 4. RSTART, WRITE 0x91 (ACK), READ 1 with ACK (SDA low), END; 100 us; END
//    alone; 100 us; STOP. The byte read is the register at the tmp105
//    pointer: temperature MSB 0x19 (25 degrees C) if phase 1 did not reach
//    the tmp105, the configuration 0x00 if it did.
// 5. 20 kHz, I2C_SCL_STOP_SETUP 0x400 + 400 (10 bits: 400 cycles), stop
//    hold 2000 cycles. RSTART, WRITE 0x20 (ack check off), STOP. The marker
//    toggles as soon as TRANS_COMPLETE is seen.
// 6. As 5 with stop hold 1000 cycles.
//
// Then "i2c_wire a=<INT_RAW 1> b=<INT_RAW 2> read=<byte of 4> done" on
// UART0, hexadecimal.

#include <stdint.h>

#include "driver/gpio.h"
#include "esp_rom_gpio.h"
#include "esp_rom_sys.h"
#include "soc/dport_reg.h"
#include "soc/gpio_sig_map.h"
#include "soc/i2c_reg.h"

#define SCL GPIO_NUM_18
#define SDA GPIO_NUM_19
#define MARKER GPIO_NUM_21

#define RSTART 0
#define WRITE 1
#define READ 2
#define STOP 3
#define END 4

#define CHECK (1u << 8)
#define NACK (1u << 10)

#define ACK_ERR (1u << 10)
#define TRANS_COMPLETE (1u << 7)
#define END_DETECT (1u << 3)

static int marker;

static uint32_t cmd(int opcode, int bytes, uint32_t flags)
{
	return ((uint32_t)opcode << 11) | flags | (uint32_t)bytes;
}

static void toggle(void)
{
	marker = !marker;
	gpio_set_level(MARKER, marker);
}

// Bus timing in 80 MHz cycles: SCL low and high, stop setup, stop hold.
static void timing(uint32_t half, uint32_t stop_setup, uint32_t stop_hold)
{
	REG_WRITE(I2C_SCL_LOW_PERIOD_REG(0), half - 1);
	REG_WRITE(I2C_SCL_HIGH_PERIOD_REG(0), half - 7);
	REG_WRITE(I2C_SDA_HOLD_REG(0), half / 4);
	REG_WRITE(I2C_SDA_SAMPLE_REG(0), half / 2);
	REG_WRITE(I2C_SCL_START_HOLD_REG(0), half);
	REG_WRITE(I2C_SCL_RSTART_SETUP_REG(0), half);
	REG_WRITE(I2C_SCL_STOP_SETUP_REG(0), stop_setup);
	REG_WRITE(I2C_SCL_STOP_HOLD_REG(0), stop_hold);
}

static void push(const uint8_t *bytes, int n)
{
	for (int i = 0; i < n; i++)
		REG_WRITE(I2C_DATA_APB_REG(0), bytes[i]);
}

// Runs the command list until one of `until` is in INT_RAW; returns INT_RAW
// and clears it.
static uint32_t run(const uint32_t *cmds, int n, uint32_t until)
{
	for (int i = 0; i < n; i++)
		REG_WRITE(I2C_COMD0_REG(0) + 4 * i, cmds[i]);
	REG_SET_BIT(I2C_CTR_REG(0), I2C_TRANS_START);
	uint32_t raw;
	while (!((raw = REG_READ(I2C_INT_RAW_REG(0))) & until))
		;
	REG_WRITE(I2C_INT_CLR_REG(0), 0xffffffff);
	return raw;
}

static void idle(void)
{
	while (REG_READ(I2C_SR_REG(0)) & I2C_BUS_BUSY)
		;
}

static void fifo_reset(void)
{
	REG_SET_BIT(I2C_FIFO_CONF_REG(0), I2C_TX_FIFO_RST | I2C_RX_FIFO_RST);
	REG_CLR_BIT(I2C_FIFO_CONF_REG(0), I2C_TX_FIFO_RST | I2C_RX_FIFO_RST);
}

static void pad(gpio_num_t pin, uint32_t signal)
{
	gpio_set_direction(pin, GPIO_MODE_INPUT_OUTPUT_OD);
	gpio_set_pull_mode(pin, GPIO_PULLUP_ONLY);
	esp_rom_gpio_connect_out_signal(pin, signal, false, false);
}

void app_main(void)
{
	static const uint8_t probe[] = { 0x20, 0x90, 0x01 };
	static const uint8_t tmp105_read = 0x91;
	static const uint8_t tmp105_write = 0x90;
	static const uint8_t nobody = 0x20;

	gpio_reset_pin(MARKER);
	gpio_set_direction(MARKER, GPIO_MODE_OUTPUT);
	gpio_set_level(MARKER, 0);

	DPORT_SET_PERI_REG_MASK(DPORT_PERIP_CLK_EN_REG, DPORT_I2C_EXT0_CLK_EN);
	DPORT_CLEAR_PERI_REG_MASK(DPORT_PERIP_RST_EN_REG, DPORT_I2C_EXT0_RST);
	// Master, SCL and SDA open drain.
	REG_WRITE(I2C_CTR_REG(0), I2C_MS_MODE | I2C_SCL_FORCE_OUT | I2C_SDA_FORCE_OUT);
	REG_WRITE(I2C_SCL_FILTER_CFG_REG(0), 0);
	REG_WRITE(I2C_SDA_FILTER_CFG_REG(0), 0);
	timing(400, 400, 400);
	pad(SCL, I2CEXT0_SCL_OUT_IDX);
	pad(SDA, I2CEXT0_SDA_OUT_IDX);
	esp_rom_delay_us(100);
	toggle();

	// 1
	fifo_reset();
	push(probe, sizeof(probe));
	const uint32_t list1[] = { cmd(RSTART, 0, 0), cmd(WRITE, 3, 0), cmd(STOP, 0, 0) };
	uint32_t a = run(list1, 3, TRANS_COMPLETE | ACK_ERR);
	idle();
	toggle();

	// 2
	fifo_reset();
	push(probe, sizeof(probe));
	const uint32_t list2[] = { cmd(RSTART, 0, 0), cmd(WRITE, 3, CHECK), cmd(STOP, 0, 0) };
	uint32_t b = run(list2, 3, TRANS_COMPLETE | ACK_ERR);
	idle();
	toggle();

	// 3
	fifo_reset();
	push(&tmp105_write, 1);
	const uint32_t list3a[] = { cmd(RSTART, 0, 0), cmd(WRITE, 1, CHECK), cmd(END, 0, 0) };
	run(list3a, 3, END_DETECT | ACK_ERR);
	esp_rom_delay_us(100);
	const uint32_t list3b[] = { cmd(WRITE, 0, 0), cmd(STOP, 0, 0) };
	run(list3b, 2, TRANS_COMPLETE);
	idle();
	toggle();

	// 4
	fifo_reset();
	push(&tmp105_read, 1);
	const uint32_t list4a[] = {
		cmd(RSTART, 0, 0), cmd(WRITE, 1, CHECK), cmd(READ, 1, 0), cmd(END, 0, 0),
	};
	run(list4a, 4, END_DETECT | ACK_ERR);
	esp_rom_delay_us(100);
	const uint32_t list4b[] = { cmd(END, 0, 0) };
	run(list4b, 1, END_DETECT);
	esp_rom_delay_us(100);
	const uint32_t list4c[] = { cmd(STOP, 0, 0) };
	run(list4c, 1, TRANS_COMPLETE);
	idle();
	uint32_t read = REG_READ(REG_I2C_BASE(0) + 0x1c) & 0xff;
	fifo_reset();
	toggle();

	// 5 and 6
	const uint32_t holds[] = { 2000, 1000 };
	for (int i = 0; i < 2; i++) {
		timing(2000, 0x400 + 400, holds[i]);
		fifo_reset();
		push(&nobody, 1);
		const uint32_t list5[] = { cmd(RSTART, 0, 0), cmd(WRITE, 1, 0), cmd(STOP, 0, 0) };
		run(list5, 3, TRANS_COMPLETE);
		toggle();
		idle();
		esp_rom_delay_us(100);
	}

	esp_rom_printf("i2c_wire a=%x b=%x read=%x done\n", a, b, read);
}
