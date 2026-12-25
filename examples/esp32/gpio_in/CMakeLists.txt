# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
cmake_minimum_required(VERSION 3.22)
set(EXTRA_COMPONENT_DIRS ${CMAKE_CURRENT_LIST_DIR}/../../components/lohuwika_gpio_in)
include($ENV{IDF_PATH}/tools/cmake/project.cmake)
project(gpio_in)
