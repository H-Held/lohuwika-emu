// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The MSpice Authors

//! emu#045: pin functions of the `esp32` and `esp32s3` targets against an
//! own reference table of the public Espressif datasheets (ESP32 Series
//! datasheet, ESP32-S3 Series datasheet, ESP32-WROOM-32E / WROVER-E and
//! ESP32-S3-WROOM-1 module datasheets). The table is written from the pin
//! lists, not copied. Assumptions: `docs/esp32-validation.md`.
//!
//! Two kinds of test:
//! - positive and negative checks that pass today: pin set, outputs, UART
//!   pins, strapping (ESP32-S3), module table;
//! - gap tests, `#[ignore = "gap emu#NNN: ..."]`: the real chip has the
//!   function, the target does not offer it yet. Each names its bug ticket.
//!   Run them with `cargo test -- --ignored`; they fail until fixed.

use std::collections::BTreeSet;

use super::{Chip, ESP32, ESP32S3, pin_caps, uart_receiver};
use crate::module::{PsramMode, modules};

/// Reference data of one chip. Pin numbers are GPIO numbers.
struct Reference {
    chip: &'static Chip,
    /// GPIO pads of the die (all packages).
    gpios: &'static [u32],
    /// Pads without output driver.
    input_only: &'static [u32],
    /// ADC1 and ADC2 channels.
    adc: &'static [u32],
    /// DAC outputs.
    dac: &'static [u32],
    /// Capacitive touch channels.
    touch: &'static [u32],
    /// Latched at reset (boot mode, flash voltage, log, JTAG source).
    strapping: &'static [u32],
    /// Default (TX, RX) of UART0, UART1, ...
    uart: &'static [(u32, u32)],
    /// SPI flash bus: taken by the flash on every module.
    flash_bus: &'static [u32],
    /// Taken by quad PSRAM on modules with PSRAM.
    psram_quad: &'static [u32],
    /// Taken in addition by octal PSRAM.
    psram_octal: &'static [u32],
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

const ESP32_GPIOS: [u32; 35] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 25, 26,
    27, 32, 33, 34, 35, 36, 37, 38, 39,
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
const ESP32_INPUT_ONLY: [u32; 6] = range::<6>(34);
const ESP32_FLASH: [u32; 6] = range::<6>(6);
const ESP32S3_FLASH: [u32; 7] = range::<7>(26);

static ESP32_REF: Reference = Reference {
    chip: &ESP32,
    // GPIO20: pad only in the ESP32-PICO-V3 package; ESP-IDF's valid mask
    // has it (assumed: keep it, as the target does).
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

static ESP32S3_REF: Reference = Reference {
    chip: &ESP32S3,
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

fn name(gpio: u32) -> String {
    format!("GPIO{gpio}")
}

fn target_gpios(chip: &Chip) -> BTreeSet<u32> {
    chip.pins
        .iter()
        .filter_map(|pin| pin.strip_prefix("GPIO")?.parse().ok())
        .collect()
}

fn both() -> [&'static Reference; 2] {
    [&ESP32_REF, &ESP32S3_REF]
}

// ------------------------------------------------------------ pass today

#[test]
fn pin_set_is_the_datasheet_pin_set() {
    // Every GPIO pad of the die is a target pin, no other GPIO.
    for r in both() {
        let want: BTreeSet<u32> = r.gpios.iter().copied().collect();
        assert_eq!(target_gpios(r.chip), want, "{}", r.chip.id);
    }
}

#[test]
fn pins_the_chip_lacks_are_not_offered() {
    // Negative: numbers without a pad.
    let lacks: [(&Chip, &[u32]); 2] = [
        (&ESP32, &[24, 28, 29, 30, 31, 40, 41, 48]),
        (&ESP32S3, &[22, 23, 24, 25, 49, 50, 63]),
    ];
    for (chip, gpios) in lacks {
        for gpio in gpios {
            assert!(
                !chip.pins.contains(&name(*gpio).as_str()),
                "{} {gpio}",
                chip.id
            );
        }
    }
    for pin in ["GPIO", "GPIO-1", "IO2", "gpio2", "D2", "VDD3P3"] {
        assert!(
            !ESP32.pins.contains(&pin) && !ESP32S3.pins.contains(&pin),
            "{pin}"
        );
    }
}

#[test]
fn output_driver_exactly_where_the_datasheet_has_one() {
    for r in both() {
        for gpio in r.gpios {
            let output = !r.input_only.contains(gpio);
            assert_eq!(
                pin_caps(r.chip, &name(*gpio)).output,
                output,
                "{} GPIO{gpio}",
                r.chip.id
            );
        }
    }
}

#[test]
fn input_only_pins_refuse_output() {
    // Negative: ESP32 GPIO34 to GPIO39 have no driver; reason text names it.
    for gpio in ESP32_INPUT_ONLY {
        let pin = name(gpio);
        assert!(!pin_caps(&ESP32, &pin).output, "{pin}");
        assert!(ESP32.input_only.contains(&pin.as_str()), "{pin}");
    }
    assert!(ESP32S3.input_only.is_empty());
}

#[test]
fn en_is_an_input_without_output() {
    let caps = pin_caps(&ESP32S3, "EN");
    assert_eq!((caps.output, caps.input, caps.adc), (false, true, false));
    // Negative: `EN` is no GPIO, has no UART and is not a strapping pin.
    assert!(!uart_receiver(&ESP32S3, "EN"));
    assert!(!ESP32S3.strapping.contains(&"EN"));
}

#[test]
fn default_uart_pins_are_the_datasheet_ones() {
    for r in both() {
        let got: Vec<(String, String)> = r
            .chip
            .uart_pins
            .iter()
            .map(|(tx, rx)| ((*tx).to_string(), (*rx).to_string()))
            .collect();
        let want: Vec<(String, String)> = r
            .uart
            .iter()
            .map(|(tx, rx)| (name(*tx), name(*rx)))
            .collect();
        assert_eq!(got, want, "{}", r.chip.id);
        for (n, (tx, _)) in r.uart.iter().enumerate() {
            assert_eq!((r.chip.uart_tx_pin)(&n.to_string()), name(*tx));
        }
    }
    // Negative: ESP32 UART RX only on the default pins (no matrix model).
    assert!(!uart_receiver(&ESP32, "GPIO4"));
    assert!(uart_receiver(&ESP32, "GPIO16"));
}

#[test]
fn esp32s3_strapping_pins_are_the_datasheet_ones() {
    let got: BTreeSet<String> = ESP32S3.strapping.iter().map(|p| (*p).to_string()).collect();
    let want: BTreeSet<String> = ESP32S3_REF.strapping.iter().map(|g| name(*g)).collect();
    assert_eq!(got, want);
    // Negative: GPIO2 and GPIO5 strap the ESP32, not the ESP32-S3.
    assert!(!ESP32S3.strapping.contains(&"GPIO2") && !ESP32S3.strapping.contains(&"GPIO5"));
}

#[test]
fn no_pin_offers_a_mode_the_chip_cannot_have() {
    // Negative, stays true after the gaps are closed: `adc` only on ADC
    // channels, `out` never on input-only pads, nothing on missing pads.
    for r in both() {
        for pin in r.chip.pins {
            let caps = pin_caps(r.chip, pin);
            let Some(gpio) = pin.strip_prefix("GPIO").and_then(|n| n.parse::<u32>().ok()) else {
                assert!(!caps.adc, "{} {pin}", r.chip.id);
                continue;
            };
            assert!(r.gpios.contains(&gpio), "{} {pin}", r.chip.id);
            if caps.adc {
                assert!(r.adc.contains(&gpio), "{} {pin} adc", r.chip.id);
            }
            if caps.output {
                assert!(!r.input_only.contains(&gpio), "{} {pin} out", r.chip.id);
            }
        }
    }
}

#[test]
fn reference_table_is_consistent() {
    // Guards the table itself: every function pin is a pad of the die.
    for r in both() {
        let lists: [&[u32]; 7] = [
            r.input_only,
            r.adc,
            r.dac,
            r.touch,
            r.strapping,
            r.flash_bus,
            r.psram_octal,
        ];
        for list in lists.iter().chain([&r.psram_quad]) {
            for gpio in *list {
                assert!(r.gpios.contains(gpio), "{} GPIO{gpio}", r.chip.id);
            }
        }
        for (tx, rx) in r.uart {
            assert!(r.gpios.contains(tx) && r.gpios.contains(rx));
            assert!(!r.input_only.contains(tx), "{} TX GPIO{tx}", r.chip.id);
        }
    }
    assert_eq!(ESP32_REF.adc.len(), 18);
    assert_eq!(ESP32S3_REF.adc.len(), 20);
}

// ------------------------------------------------------------ modules

/// `(flash MiB, PSRAM MiB)` from a module name, e.g. `...-n8r2` = (8, 2).
fn sizes_in_name(name: &str) -> (u32, u32) {
    let last = name.rsplit('-').next().unwrap_or_default();
    let rest = last.strip_prefix('n').unwrap_or_default();
    let (flash, psram) = rest.split_once('r').unwrap_or((rest, "0"));
    (flash.parse().unwrap_or(0), psram.parse().unwrap_or(0))
}

#[test]
fn module_sizes_match_their_names_and_chip() {
    for m in modules() {
        let (flash, psram) = sizes_in_name(&m.name);
        assert_eq!((m.flash_mib, m.psram_mib), (flash, psram), "{}", m.name);
        let (sram, rtc) = match m.chip {
            "esp32" => (520, 8),
            "esp32s3" => (512, 8),
            other => panic!("chip {other}"),
        };
        assert_eq!(
            (m.sram_kib, m.rtc_fast_kib, m.rtc_slow_kib),
            (sram, rtc, rtc),
            "{}",
            m.name
        );
        assert_eq!(
            m.psram_mode == PsramMode::None,
            m.psram_mib == 0,
            "{}",
            m.name
        );
        assert_eq!(m.flash_bytes(), u64::from(flash) << 20, "{}", m.name);
    }
}

#[test]
fn module_variants_cover_every_size() {
    for (chip, psram) in [("esp32", vec![0, 2, 8]), ("esp32s3", vec![0, 2, 8])] {
        for flash in [4, 8, 16] {
            for p in &psram {
                assert!(
                    modules()
                        .iter()
                        .any(|m| m.chip == chip && m.flash_mib == flash && m.psram_mib == *p),
                    "{chip} n{flash}r{p}"
                );
            }
        }
    }
}

#[test]
fn psram_modes_follow_the_chip() {
    // Negative: the ESP32 has no octal PSRAM; S3 8 MiB modules are octal.
    for m in modules() {
        match (m.chip, m.psram_mib) {
            ("esp32", 0) | ("esp32s3", 0) => assert_eq!(m.psram_mode, PsramMode::None),
            ("esp32", _) => assert_eq!(m.psram_mode, PsramMode::Quad, "{}", m.name),
            ("esp32s3", 2) => assert_eq!(m.psram_mode, PsramMode::Quad, "{}", m.name),
            ("esp32s3", 8) => assert_eq!(m.psram_mode, PsramMode::Octal, "{}", m.name),
            _ => panic!("{}", m.name),
        }
    }
}

#[test]
fn esp32_sees_at_most_4_mib_psram() {
    // ESP32 maps 4 MiB of PSRAM; the upper 4 MiB of 8 MiB modules need
    // himem bank switching (not modelled, docs/memory.md).
    for m in modules() {
        let want = if m.chip == "esp32" {
            m.psram_mib.min(4)
        } else {
            m.psram_mib
        };
        assert_eq!(m.emulated_psram_mib(), want, "{}", m.name);
    }
}

// ------------------------------------------------------------ gaps

#[test]
#[ignore = "gap emu#046: GPIO input model only on EN, strapping and UART RX pins"]
fn every_gpio_is_an_input() {
    for r in both() {
        for gpio in r.gpios {
            assert!(
                pin_caps(r.chip, &name(*gpio)).input,
                "{} GPIO{gpio}",
                r.chip.id
            );
        }
    }
}

#[test]
fn gap_046_actual_input_pins() {
    // Today's behaviour, so a change is seen: S3 inputs = EN, strapping,
    // default UART RX; ESP32 inputs = default UART RX.
    let inputs = |chip: &Chip| -> BTreeSet<&str> {
        chip.pins
            .iter()
            .copied()
            .filter(|p| pin_caps(chip, p).input)
            .collect()
    };
    assert_eq!(
        inputs(&ESP32S3),
        BTreeSet::from([
            "EN", "GPIO0", "GPIO3", "GPIO18", "GPIO44", "GPIO45", "GPIO46"
        ])
    );
    assert_eq!(inputs(&ESP32), BTreeSet::from(["GPIO16", "GPIO3", "GPIO9"]));
}

#[test]
#[ignore = "gap emu#047: no adc mode on the ADC channels"]
fn adc_channels_offer_adc() {
    for r in both() {
        for gpio in r.adc {
            assert!(
                pin_caps(r.chip, &name(*gpio)).adc,
                "{} GPIO{gpio}",
                r.chip.id
            );
        }
    }
}

#[test]
fn gap_047_no_pin_offers_adc_today() {
    for r in both() {
        assert!(
            r.chip.pins.iter().all(|p| !pin_caps(r.chip, p).adc),
            "{}",
            r.chip.id
        );
    }
}

#[test]
#[ignore = "gap emu#048: ESP32 target has no EN and no strapping inputs"]
fn esp32_has_en_and_strapping_pins() {
    assert!(ESP32.pins.contains(&"EN"));
    let got: BTreeSet<String> = ESP32.strapping.iter().map(|p| (*p).to_string()).collect();
    let want: BTreeSet<String> = ESP32_REF.strapping.iter().map(|g| name(*g)).collect();
    assert_eq!(got, want);
}

#[test]
fn gap_048_esp32_without_en_today() {
    assert!(!ESP32.pins.contains(&"EN"));
    assert!(ESP32.strapping.is_empty());
}

/// Pins the module itself uses (flash, PSRAM): a board cannot use them.
fn module_reserved(r: &Reference, psram: PsramMode) -> Vec<u32> {
    let mut out = r.flash_bus.to_vec();
    if psram != PsramMode::None {
        out.extend(r.psram_quad);
    }
    if psram == PsramMode::Octal {
        out.extend(r.psram_octal);
    }
    out
}

#[test]
fn module_reserved_pins_per_variant() {
    // Reference only: what `serve --module` should refuse (emu#049).
    let s3 = |mode| module_reserved(&ESP32S3_REF, mode);
    assert_eq!(s3(PsramMode::None), (26..=32).collect::<Vec<_>>());
    assert_eq!(s3(PsramMode::Quad), (26..=32).collect::<Vec<_>>());
    assert_eq!(s3(PsramMode::Octal), (26..=37).collect::<Vec<_>>());
    assert_eq!(
        module_reserved(&ESP32_REF, PsramMode::None),
        (6..=11).collect::<Vec<_>>()
    );
    assert_eq!(
        module_reserved(&ESP32_REF, PsramMode::Quad),
        vec![6, 7, 8, 9, 10, 11, 16, 17]
    );
}

#[test]
#[ignore = "gap emu#049: serve --module still offers the flash and PSRAM pins as outputs"]
fn module_refuses_its_flash_and_psram_pins() {
    // The pin list does not depend on the module today (Chip is static).
    for m in modules() {
        let r = if m.chip == "esp32" {
            &ESP32_REF
        } else {
            &ESP32S3_REF
        };
        for gpio in module_reserved(r, m.psram_mode) {
            assert!(
                !pin_caps(r.chip, &name(gpio)).output,
                "{} GPIO{gpio} belongs to the module",
                m.name
            );
        }
    }
}
