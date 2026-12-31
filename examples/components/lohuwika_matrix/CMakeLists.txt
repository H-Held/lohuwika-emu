# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
idf_component_register(SRCS "lohuwika_matrix.c" INCLUDE_DIRS "include"
    PRIV_REQUIRES esp_driver_gpio esp_driver_uart esp_driver_ledc esp_driver_i2c
        esp_driver_spi esp_adc esp_driver_dac esp_driver_touch_sens esp_hal_touch_sens
        esp_rom freertos)
