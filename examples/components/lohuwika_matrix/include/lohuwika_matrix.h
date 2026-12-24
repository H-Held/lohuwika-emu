// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors
//
// lohuwika_matrix (emu#079): command firmware for the chip matrix run.
// Reads lines `<pin> <function> [args]` on UART0 (115200 baud 8N1),
// configures the pin and answers `ok [values]` or `err <reason>`. Command
// and answer format: tickets/079-pin-function-matrix-run/contract.md (later
// docs/esp32-matrix-run.md).

#pragma once

void lohuwika_matrix_run(void);
