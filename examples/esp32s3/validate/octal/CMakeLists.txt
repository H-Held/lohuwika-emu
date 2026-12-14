# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
#
# validate with octal PSRAM (esp32-s3-wroom-1-*r8 modules); same source.
cmake_minimum_required(VERSION 3.22)
# Only these components: examples/components/esp_wifi is the Wi-Fi shim of
# emu#025 and would replace ESP-IDF's esp_wifi here.
set(EXTRA_COMPONENT_DIRS ${CMAKE_CURRENT_LIST_DIR}/../../../components/lohuwika_mem
    ${CMAKE_CURRENT_LIST_DIR}/../../../components/lohuwika_validate)
include($ENV{IDF_PATH}/tools/cmake/project.cmake)
project(validate_octal)
