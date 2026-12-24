# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
idf_component_register(SRCS "main.c"
    PRIV_REQUIRES bt lohuwika_ble nvs_flash esp_driver_gpio)
