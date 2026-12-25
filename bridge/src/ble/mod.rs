// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Bluetooth Low Energy on the simulated radio medium (emu#027). The
//! firmware keeps its host stack (NimBLE); a transport component
//! (`examples/components/lohuwika_ble/`) sends its HCI packets through the
//! QEMU device `lohuwika-wifi` to the simulated controller here
//! ([`controller::Controller`]). Frames travel over [`crate::radio::Medium`],
//! run by [`crate::wifi::World`]. Simulated phones (`[[radio.ble_central]]`)
//! run a script ([`script`]). Docs: `docs/ble.md`.

pub mod controller;
mod link;
pub mod pdu;
pub mod phone;
pub mod script;
