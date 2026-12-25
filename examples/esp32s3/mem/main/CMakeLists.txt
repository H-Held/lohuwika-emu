# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
idf_component_register(SRCS "../../../mem.c" PRIV_REQUIRES lohuwika_mem spi_flash esp_psram heap)
