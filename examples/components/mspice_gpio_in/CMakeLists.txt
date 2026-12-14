# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The MSpice Authors
idf_component_register(SRCS "mspice_gpio_in.c" INCLUDE_DIRS "include"
    PRIV_REQUIRES esp_driver_gpio esp_rom freertos)
