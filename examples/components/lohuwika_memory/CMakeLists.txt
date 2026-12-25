# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
idf_component_register(SRCS "lohuwika_memory.c" INCLUDE_DIRS "include"
    PRIV_REQUIRES nvs_flash esp_partition spi_flash esp_psram heap esp_rom esp_system
                  esp_hal_uart freertos)
