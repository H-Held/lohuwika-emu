/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/*
 * ESP32 LED PWM controller (LEDC), emu#021: high-speed and low-speed
 * groups, 8 channels and 4 timers each. Register layout: ESP-IDF
 * components/soc/esp32/register/soc/ledc_reg.h. Replaces the Espressif
 * model misc.esp32.ledc (duty as LED intensity only) in the esp32 machine.
 * Like esp32s3_ledc.c, the model computes the waveform of a channel; the
 * GPIO model asks for it through the GPIO matrix (signals
 * LEDC_HS_SIG_OUT0_IDX + n and LEDC_LS_SIG_OUT0_IDX + n) and reports it.
 */

#pragma once

#include "hw/sysbus.h"
#include "hw/gpio/esp32_gpio.h"

#define TYPE_LOHUWIKA_ESP32_LEDC "lohuwika.esp32.ledc"
OBJECT_DECLARE_SIMPLE_TYPE(LoHuWiKaEsp32LedcState, LOHUWIKA_ESP32_LEDC)

/* Groups: 0 high speed, 1 low speed */
#define LOHUWIKA_ESP32_LEDC_GROUPS 2
#define LOHUWIKA_ESP32_LEDC_CHANNELS 8
#define LOHUWIKA_ESP32_LEDC_TIMERS 4
/* LEDC_HS_SIG_OUT0_IDX in ESP-IDF soc/gpio_sig_map.h; LS follows at +8 */
#define LOHUWIKA_ESP32_LEDC_SIGNAL0 71

struct LoHuWiKaEsp32LedcState {
    SysBusDevice parent_obj;
    MemoryRegion iomem;
    Esp32GpioState *gpio;

    /* Registers as written, [group][channel or timer] */
    uint32_t ch_conf0[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_CHANNELS];
    uint32_t ch_hpoint[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_CHANNELS];
    uint32_t ch_duty[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_CHANNELS];
    uint32_t ch_conf1[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_CHANNELS];
    uint32_t timer_conf[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_TIMERS];
    uint32_t conf;
    uint32_t int_raw;
    uint32_t int_ena;

    /* Values in effect */
    uint32_t duty[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_CHANNELS];
    uint32_t timer_sel[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_CHANNELS];
    bool out_en[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_CHANNELS];
    uint32_t duty_res[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_TIMERS];
    uint32_t clk_div[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_TIMERS];
    bool tick_sel[LOHUWIKA_ESP32_LEDC_GROUPS][LOHUWIKA_ESP32_LEDC_TIMERS];
};
