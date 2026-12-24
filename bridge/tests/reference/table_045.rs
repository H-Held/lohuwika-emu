// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#045: own reference table of the datasheet pin functions of the
//! `esp32` and `esp32s3` chips (ESP32 Series datasheet, ESP32-S3 Series
//! datasheet, ESP32-WROOM-32E / WROVER-E and ESP32-S3-WROOM-1 module
//! datasheets). Written from the pin lists, not copied. Used by
//! `bridge/src/qemu_reference.rs` (target against table) and
//! `bridge/tests/matrix.rs` (emu#078 R4: table against the chip matrix).

#![allow(dead_code)]

/// Reference data of one chip. Pin numbers are GPIO numbers.
pub struct Reference {
    /// Target id.
    pub chip: &'static str,
    /// GPIO pads of the die (all packages).
    pub gpios: &'static [u32],
    /// Pads without output driver.
    pub input_only: &'static [u32],
    /// ADC1 and ADC2 channels.
    pub adc: &'static [u32],
    /// DAC outputs.
    pub dac: &'static [u32],
    /// Capacitive touch channels.
    pub touch: &'static [u32],
    /// Latched at reset (boot mode, flash voltage, log, JTAG source).
    pub strapping: &'static [u32],
    /// Default (TX, RX) of UART0, UART1, ...
    pub uart: &'static [(u32, u32)],
    /// SPI flash bus: taken by the flash on every module.
    pub flash_bus: &'static [u32],
    /// Taken by quad PSRAM on modules with PSRAM.
    pub psram_quad: &'static [u32],
    /// Taken in addition by octal PSRAM.
    pub psram_octal: &'static [u32],
}

const fn range<const N: usize>(from: u32) -> [u32; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = from + i as u32;
        i += 1;
    }
    out
}

// TC-078-1: without GPIO20 (ESP32 Series Datasheet v5.3, Table 2-1 and
// section 4.8.1: 34 GPIOs; GPIO20 is a pad of the ESP32-PICO-V3 only).
const ESP32_GPIOS: [u32; 34] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 21, 22, 23, 25, 26, 27,
    32, 33, 34, 35, 36, 37, 38, 39,
];
const ESP32S3_GPIOS: [u32; 45] = {
    let mut out = [0; 45];
    let mut i = 0;
    while i < 22 {
        out[i] = i as u32;
        i += 1;
    }
    while i < 45 {
        out[i] = i as u32 + 4;
        i += 1;
    }
    out
};
const ESP32S3_ADC: [u32; 20] = range::<20>(1);
const ESP32S3_TOUCH: [u32; 14] = range::<14>(1);
pub const ESP32_INPUT_ONLY: [u32; 6] = range::<6>(34);
const ESP32_FLASH: [u32; 6] = range::<6>(6);
const ESP32S3_FLASH: [u32; 7] = range::<7>(26);

pub static ESP32_REF: Reference = Reference {
    chip: "esp32",
    gpios: &ESP32_GPIOS,
    input_only: &ESP32_INPUT_ONLY,
    adc: &[
        32, 33, 34, 35, 36, 37, 38, 39, // ADC1
        0, 2, 4, 12, 13, 14, 15, 25, 26, 27, // ADC2 (not with Wi-Fi on)
    ],
    dac: &[25, 26],
    touch: &[0, 2, 4, 12, 13, 14, 15, 27, 32, 33],
    strapping: &[0, 2, 5, 12, 15],
    uart: &[(1, 3), (10, 9), (17, 16)],
    flash_bus: &ESP32_FLASH,
    // WROVER-E and WROOM-32E with PSRAM (assumed for both).
    psram_quad: &[16, 17],
    psram_octal: &[],
};

pub static ESP32S3_REF: Reference = Reference {
    chip: "esp32s3",
    gpios: &ESP32S3_GPIOS,
    input_only: &[],
    adc: &ESP32S3_ADC,
    dac: &[],
    touch: &ESP32S3_TOUCH,
    strapping: &[0, 3, 45, 46],
    uart: &[(43, 44), (17, 18)],
    // SPICS1, SPIHD, SPIWP, SPICS0, SPICLK, SPIQ, SPID: flash and quad PSRAM.
    flash_bus: &ESP32S3_FLASH,
    psram_quad: &[],
    // SPIIO4 to SPIIO7, SPIDQS.
    psram_octal: &[33, 34, 35, 36, 37],
};
