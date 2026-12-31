// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#045: pin functions of the `esp32` and `esp32s3` targets against an
//! own reference table of the public Espressif datasheets (ESP32 Series
//! datasheet, ESP32-S3 Series datasheet, ESP32-WROOM-32E / WROVER-E and
//! ESP32-S3-WROOM-1 module datasheets). The table is written from the pin
//! lists, not copied. Assumptions: `docs/esp32-validation.md`.
//!
//! Two kinds of test:
//! - positive and negative checks that pass today: pin set, outputs, UART
//!   pins, strapping, module table;
//! - gap tests, `#[ignore = "gap emu#NNN: ..."]`: the real chip has the
//!   function, the target does not offer it yet. Each names its bug ticket.
//!   Run them with `cargo test -- --ignored`; they fail until fixed.

use std::collections::BTreeSet;

use super::{Chip, ESP32, ESP32S3, pin_caps, uart_receiver};
use crate::PinCaps;
use crate::module::{Module, PsramMode, modules};

#[path = "../tests/reference/table_045.rs"]
mod table_045;

use table_045::{ESP32_INPUT_ONLY, Reference as Table045};

/// The 045 table of one chip with its target.
struct Reference {
    chip: &'static Chip,
    table: &'static Table045,
}

impl std::ops::Deref for Reference {
    type Target = Table045;

    fn deref(&self) -> &Table045 {
        self.table
    }
}

static ESP32_REF: Reference = Reference {
    chip: &ESP32,
    table: &table_045::ESP32_REF,
};

static ESP32S3_REF: Reference = Reference {
    chip: &ESP32S3,
    table: &table_045::ESP32S3_REF,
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
        (&ESP32, &[20, 24, 28, 29, 30, 31, 40, 41, 48]),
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
                pin_caps(r.chip, None, &name(*gpio)).output,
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
        assert!(!pin_caps(&ESP32, None, &pin).output, "{pin}");
        assert!(ESP32.input_only.contains(&pin.as_str()), "{pin}");
    }
    assert!(ESP32S3.input_only.is_empty());
}

#[test]
fn en_is_an_input_without_output() {
    let caps = pin_caps(&ESP32S3, None, "EN");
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
    // TC-090-3: since emu#090 the ESP32 routes UART RX through the GPIO
    // matrix (was: only the default pins). Negative: EN never receives.
    assert!(uart_receiver(&ESP32, "GPIO4"));
    assert!(uart_receiver(&ESP32, "GPIO16"));
    assert!(!uart_receiver(&ESP32, "EN"));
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
            let caps = pin_caps(r.chip, None, pin);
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
fn every_gpio_is_an_input() {
    // emu#046: was a gap test (ignored); `gap_046_actual_input_pins` removed
    // (TC-046-1).
    for r in both() {
        for gpio in r.gpios {
            assert!(
                pin_caps(r.chip, None, &name(*gpio)).input,
                "{} GPIO{gpio}",
                r.chip.id
            );
        }
    }
}

#[test]
fn adc_channels_offer_adc() {
    // TC-047-1: was ignored; `gap_047_no_pin_offers_adc_today` removed.
    for r in both() {
        for gpio in r.adc {
            assert!(
                pin_caps(r.chip, None, &name(*gpio)).adc,
                "{} GPIO{gpio}",
                r.chip.id
            );
        }
    }
}

#[test]
fn esp32_has_en_and_strapping_pins() {
    assert!(ESP32.pins.contains(&"EN"));
    let got: BTreeSet<String> = ESP32.strapping.iter().map(|p| (*p).to_string()).collect();
    let want: BTreeSet<String> = ESP32_REF.strapping.iter().map(|g| name(*g)).collect();
    assert_eq!(got, want);
}

/// ESP32-S3 SPICS1: chip select of the PSRAM on the SPI0/1 bus.
const SPICS1: u32 = 26;

/// Pins the module itself uses (flash, PSRAM): a board cannot use them.
/// TC-078-2: per module datasheet, not per PSRAM mode alone. The flash
/// alone does not use ESP32-S3 SPICS1 (ESP32-S3 Series Datasheet v2.2,
/// section 2.3.4: 6 GPIOs for flash or PSRAM, 7 for both; ESP32-S3-MINI-1
/// datasheet v1.7, Table 3-1 note b). ESP32-WROOM-32E with PSRAM uses only
/// GPIO16 (ESP32-WROOM-32E datasheet v2.1, Table 3 note 3); the WROVER-E
/// also GPIO17 (ESP32-WROVER-E datasheet v2.4, Table 3: pins 27, 28 NC).
fn module_reserved(r: &Reference, m: &Module) -> Vec<u32> {
    let psram = m.psram_mode != PsramMode::None;
    let mut out: Vec<u32> = r
        .flash_bus
        .iter()
        .copied()
        .filter(|gpio| psram || r.chip.id != "esp32s3" || *gpio != SPICS1)
        .collect();
    if psram {
        let wrover = m.name.starts_with("esp32-wrover");
        out.extend(r.psram_quad.iter().filter(|gpio| **gpio != 17 || wrover));
    }
    if m.psram_mode == PsramMode::Octal {
        out.extend(r.psram_octal);
    }
    out.sort_unstable();
    out
}

#[test]
fn module_reserved_pins_per_variant() {
    // What `serve --module` refuses (emu#049). TC-078-2: per module.
    let reserved = |name: &str| {
        let m = crate::module::find_module(name).unwrap();
        let r = if m.chip == "esp32" {
            &ESP32_REF
        } else {
            &ESP32S3_REF
        };
        module_reserved(r, m)
    };
    let range = |from: u32, to: u32| (from..=to).collect::<Vec<_>>();
    for flash in [4, 8, 16] {
        assert_eq!(
            reserved(&format!("esp32-s3-wroom-1-n{flash}")),
            range(27, 32)
        );
        assert_eq!(
            reserved(&format!("esp32-s3-wroom-1-n{flash}r2")),
            range(26, 32)
        );
        assert_eq!(
            reserved(&format!("esp32-s3-wroom-1-n{flash}r8")),
            range(26, 37)
        );
        assert_eq!(reserved(&format!("esp32-wroom-32e-n{flash}")), range(6, 11));
        assert_eq!(
            reserved(&format!("esp32-wroom-32e-n{flash}r2")),
            vec![6, 7, 8, 9, 10, 11, 16]
        );
        assert_eq!(
            reserved(&format!("esp32-wrover-e-n{flash}r8")),
            vec![6, 7, 8, 9, 10, 11, 16, 17]
        );
    }
    assert_eq!(reserved("esp32-s3-mini-1-n8"), range(27, 32));
    assert_eq!(reserved("esp32-s3-mini-1-n4r2"), range(26, 32));
}

#[test]
fn module_refuses_its_flash_and_psram_pins() {
    // TC-049-1: was ignored as a gap, with the caps of the chip alone.
    // TC-085-1: pads without a module pin (`not_led_out` of the chip
    // matrix, module datasheets) offer no mode either.
    for m in modules() {
        let r = if m.chip == "esp32" {
            &ESP32_REF
        } else {
            &ESP32S3_REF
        };
        let mut taken = module_reserved(r, m);
        let matrix = matrix_of(m.chip);
        let entry = matrix.module(&m.name).unwrap();
        taken.extend(&entry.not_led_out);
        for gpio in r.gpios {
            let pin = name(*gpio);
            let caps = pin_caps(r.chip, Some(m), &pin);
            if taken.contains(gpio) {
                assert_eq!(caps, PinCaps::default(), "{} {pin} is taken", m.name);
            } else {
                // Every other pin as on the bare chip.
                assert_eq!(caps, pin_caps(r.chip, None, &pin), "{} {pin}", m.name);
            }
        }
    }
}

// ------------------------------------------------------------ chip matrix

/// emu#078: differences between the target and the chip matrix: pins,
/// modes, input-only, ADC, strapping, UART defaults, modules.
fn target_differences(chip: &Chip, matrix: &crate::matrix::Matrix) -> Vec<String> {
    use crate::matrix::Function;
    let mut out = Vec::new();
    let pads: BTreeSet<u32> = matrix.gpios.iter().map(|g| g.gpio).collect();
    if target_gpios(chip) != pads {
        out.push(format!("{}: GPIO set differs", chip.id));
    }
    for g in &matrix.gpios {
        let pin = g.name();
        let caps = pin_caps(chip, None, &pin);
        for (what, target, want) in [
            ("output", caps.output, g.has(Function::Output)),
            ("input", caps.input, g.has(Function::Input)),
            ("adc", caps.adc, g.has(Function::Adc)),
            ("dac", chip.dac.contains(&g.gpio), g.has(Function::Dac)),
            (
                "touch",
                chip.touch.contains(&g.gpio),
                g.has(Function::Touch),
            ),
            (
                "input-only",
                chip.input_only.contains(&pin.as_str()),
                g.has(Function::InputOnly),
            ),
            (
                "strapping",
                chip.strapping.contains(&pin.as_str()),
                g.has(Function::Strapping),
            ),
        ] {
            if target != want {
                out.push(format!(
                    "{} {pin}: {what}: target {target}, matrix {want}",
                    chip.id
                ));
            }
        }
    }
    let uarts: Vec<(String, String)> = matrix
        .uarts
        .iter()
        .map(|u| (name(u.tx), name(u.rx)))
        .collect();
    let target: Vec<(String, String)> = chip
        .uart_pins
        .iter()
        .map(|(tx, rx)| ((*tx).to_string(), (*rx).to_string()))
        .collect();
    if uarts != target {
        out.push(format!("{}: UART pins differ", chip.id));
    }
    let of_chip: Vec<&Module> = modules().iter().filter(|m| m.chip == chip.id).collect();
    if of_chip.len() != matrix.modules.len() {
        out.push(format!("{}: module count differs", chip.id));
    }
    for m in of_chip {
        let Some(entry) = matrix.module(&m.name) else {
            out.push(format!("{}: not in the matrix", m.name));
            continue;
        };
        let sizes = (
            m.flash_mib,
            m.psram_mib,
            m.psram_mode,
            m.sram_kib,
            m.rtc_fast_kib,
            m.rtc_slow_kib,
        );
        let want = (
            entry.flash_mib,
            entry.psram_mib,
            entry.psram_mode,
            matrix.memory.sram_kib,
            matrix.memory.rtc_fast_kib,
            matrix.memory.rtc_slow_kib,
        );
        if sizes != want {
            out.push(format!("{}: sizes {sizes:?}, matrix {want:?}", m.name));
        }
        for gpio in &pads {
            if m.reserved(*gpio) != entry.reserved(*gpio) {
                out.push(format!("{} GPIO{gpio}: reserved differs", m.name));
            }
            if m.has_no_pin(*gpio) != entry.not_led_out.contains(gpio) {
                out.push(format!("{} GPIO{gpio}: not_led_out differs", m.name));
            }
        }
    }
    out
}

fn matrix_of(chip: &str) -> crate::matrix::Matrix {
    crate::matrix::builtin(chip).unwrap().unwrap()
}

#[test]
fn target_agrees_with_the_matrix() {
    for chip in [&ESP32, &ESP32S3] {
        assert_eq!(
            target_differences(chip, &matrix_of(chip.id)),
            Vec::<String>::new()
        );
    }
}

#[test]
fn target_check_finds_a_changed_matrix() {
    // Negative: GPIO4 without ADC, a module without its PSRAM pin.
    let text = crate::matrix::builtin_text("esp32")
        .unwrap()
        .replacen(
            "\"spi-out\", \"spi-in\", \"adc\", \"touch\"]\nadc = [2, 0]",
            "\"spi-out\", \"spi-in\", \"touch\"]",
            1,
        )
        .replacen("psram_pins = [16, 17]", "psram_pins = [16]", 1);
    let matrix = crate::matrix::parse("esp32.toml", &text).unwrap();
    assert_eq!(
        target_differences(&ESP32, &matrix),
        [
            "esp32 GPIO4: adc: target true, matrix false",
            "esp32-wrover-e-n4r8 GPIO17: reserved differs",
        ]
    );
}

#[test]
fn target_check_finds_a_changed_not_led_out() {
    // emu#085 C5: a module where GPIO37 has a pin, an S3 module without
    // GPIO33.
    let text = crate::matrix::builtin_text("esp32").unwrap().replacen(
        "not_led_out = [37, 38]",
        "not_led_out = [38]",
        1,
    );
    let matrix = crate::matrix::parse("esp32.toml", &text).unwrap();
    assert_eq!(
        target_differences(&ESP32, &matrix),
        ["esp32-wroom-32e-n4 GPIO37: not_led_out differs"]
    );
    let text = crate::matrix::builtin_text("esp32s3").unwrap().replacen(
        "psram_mode = \"none\"\nflash_pins = [27, 28, 29, 30, 31, 32]\npsram_pins = []\nnot_led_out = []",
        "psram_mode = \"none\"\nflash_pins = [27, 28, 29, 30, 31, 32]\npsram_pins = []\nnot_led_out = [33]",
        1,
    );
    let matrix = crate::matrix::parse("esp32s3.toml", &text).unwrap();
    assert_eq!(
        target_differences(&ESP32S3, &matrix),
        ["esp32-s3-mini-1-n8 GPIO33: not_led_out differs"]
    );
}
