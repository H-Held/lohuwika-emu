# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
#
# HCI transport of NimBLE to the simulated Bluetooth LE controller (emu#027).
# ESP-IDF's bt component stays unchanged and runs without its controller:
#   CONFIG_BT_ENABLED=y
#   CONFIG_BT_NIMBLE_ENABLED=y
#   CONFIG_BT_CONTROLLER_DISABLED=y
#   CONFIG_BT_NIMBLE_TRANSPORT_UART=n
# WHOLE_ARCHIVE: bt calls these functions, nothing else names them.
idf_component_register(
    SRCS lohuwika_ble.c
    PRIV_REQUIRES bt esp_hw_support
    WHOLE_ARCHIVE)
