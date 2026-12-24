/* SPDX-License-Identifier: GPL-2.0-or-later */
/* Copyright 2026 The LoHuWiKa Authors */

/* ESP32 UART hooks (emu#021), see lohuwika_esp32_uart.h. */

#include "qemu/osdep.h"
#include "qapi/error.h"
#include "hw/char/esp32_uart.h"
#include "hw/misc/lohuwika_emu.h"
#include "hw/misc/lohuwika_esp32_uart.h"

#define CONF0_TICK_REF_ALWAYS_ON  (1u << 27)
/* UART_CONF0_REG reset value (ESP-IDF uart_reg.h): 8N1, APB clock */
#define CONF0_RESET               0x0800001cu
#define REF_TICK_HZ               1000000

typedef struct LoHuWiKaEsp32UartClass {
    ESP32UARTClass parent_class;
    DeviceRealize parent_realize;
} LoHuWiKaEsp32UartClass;

#define LOHUWIKA_ESP32_UART_GET_CLASS(obj) \
    OBJECT_GET_CLASS(LoHuWiKaEsp32UartClass, obj, TYPE_LOHUWIKA_ESP32_UART)
#define LOHUWIKA_ESP32_UART_CLASS(klass) \
    OBJECT_CLASS_CHECK(LoHuWiKaEsp32UartClass, klass, TYPE_LOHUWIKA_ESP32_UART)

static const struct lohuwika_emu_model uart_model = { LOHUWIKA_EMU_ABI, "esp32.uart" };

/* One SoC per QEMU process. */
static uint32_t apb_hz = 40000000;

void lohuwika_esp32_uart_set_apb_hz(uint32_t hz)
{
    if (hz) {
        apb_hz = hz;
    }
}

static unsigned uart_index(ESP32UARTState *s)
{
    const char *name = object_get_canonical_path_component(OBJECT(s));
    size_t len = name ? strlen(name) : 0;
    return len ? (unsigned)(name[len - 1] - '0') : 0;
}

/* One bit in ps: (CLKDIV + FRAG / 16) / f_clk. */
static uint64_t bit_ps(ESP32UARTState *s)
{
    uint64_t hz = (s->reg[R_UART_CONF0] & CONF0_TICK_REF_ALWAYS_ON) ? apb_hz : REF_TICK_HZ;
    uint32_t cd = s->reg[R_UART_CLKDIV];
    uint64_t div16 = 16 * (cd & 0xfffff) + ((cd >> 20) & 0xf);
    unsigned __int128 n = (unsigned __int128)1000000000000ULL * div16;
    unsigned __int128 d = (unsigned __int128)16 * hz;
    return n ? (uint64_t)((n + d / 2) / d) : 1;
}

static void lohuwika_tx(ESP32UARTState *s, uint8_t byte)
{
    uint32_t conf0 = s->reg[R_UART_CONF0];
    char format[4] = {
        (char)('5' + ((conf0 >> 2) & 3)),
        (conf0 & 2) ? ((conf0 & 1) ? 'O' : 'E') : 'N',
        ((conf0 >> 4) & 3) == 3 ? '2' : '1',
        0,
    };
    lohuwika_emu_uart_tx(&uart_model, uart_index(s), byte, bit_ps(s), format);
}

static uint32_t lohuwika_tx_used(ESP32UARTState *s)
{
    return MIN(lohuwika_emu_uart_tx_waiting(&uart_model, uart_index(s)), UART_FIFO_LENGTH);
}

static bool lohuwika_tx_busy(ESP32UARTState *s)
{
    return lohuwika_emu_uart_tx_busy(&uart_model, uart_index(s));
}

/* A waiting byte started or the line is idle (emu#052). */
static void lohuwika_tx_moved(void *opaque)
{
    esp32_uart_update_irq(opaque);
}

static void lohuwika_rx(void *opaque, uint8_t byte)
{
    esp32_uart_receive_byte(opaque, byte);
}

static void lohuwika_reset(ESP32UARTState *s)
{
    s->reg[R_UART_CONF0] = CONF0_RESET;
}

static void uart_realize(DeviceState *dev, Error **errp)
{
    LoHuWiKaEsp32UartClass *class = LOHUWIKA_ESP32_UART_GET_CLASS(dev);
    class->parent_realize(dev, errp);
    if (lohuwika_emu_register(&uart_model) != 0) {
        error_setg(errp, "esp32.uart: lohuwika-emu ABI mismatch");
        return;
    }
    lohuwika_emu_uart_rx_handler(&uart_model, uart_index(ESP32_UART(dev)), lohuwika_rx, dev);
    lohuwika_emu_uart_tx_handler(&uart_model, uart_index(ESP32_UART(dev)), lohuwika_tx_moved, dev);
}

static void uart_class_init(ObjectClass *klass, void *data)
{
    DeviceClass *dc = DEVICE_CLASS(klass);
    ESP32UARTClass *esp32 = ESP32_UART_CLASS(klass);
    LoHuWiKaEsp32UartClass *own = LOHUWIKA_ESP32_UART_CLASS(klass);
    device_class_set_parent_realize(dc, uart_realize, &own->parent_realize);
    esp32->lohuwika_tx = lohuwika_tx;
    esp32->lohuwika_reset = lohuwika_reset;
    esp32->lohuwika_tx_used = lohuwika_tx_used;
    esp32->lohuwika_tx_busy = lohuwika_tx_busy;
    esp32->lohuwika_status_has_fsm = true;
}

static const TypeInfo uart_info = {
    .name = TYPE_LOHUWIKA_ESP32_UART,
    .parent = TYPE_ESP32_UART,
    .instance_size = sizeof(ESP32UARTState),
    .class_init = uart_class_init,
    .class_size = sizeof(LoHuWiKaEsp32UartClass),
};

static void uart_register_types(void)
{
    type_register_static(&uart_info);
}

type_init(uart_register_types)
