# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The MSpice Authors
#
# validate with octal PSRAM (esp32-s3-wroom-1-*r8 modules); same source.
cmake_minimum_required(VERSION 3.22)
set(EXTRA_COMPONENT_DIRS ${CMAKE_CURRENT_LIST_DIR}/../../../components)
include($ENV{IDF_PATH}/tools/cmake/project.cmake)
project(validate_octal)
