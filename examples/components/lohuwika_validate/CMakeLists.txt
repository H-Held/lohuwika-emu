# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
idf_component_register(SRCS "lohuwika_validate.c" INCLUDE_DIRS "include"
    PRIV_REQUIRES lohuwika_mem esp_timer nvs_flash esp_partition spi_flash esp_psram heap
                  esp_wifi esp_event esp_rom esp_system esp_hw_support esp_hal_uart freertos)
