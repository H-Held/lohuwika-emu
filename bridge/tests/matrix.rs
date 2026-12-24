// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Chip matrix files (emu#078): both files load, every entry names its
//! source, bad files give `EMU090`, the own reference table of emu#045
//! agrees, docs name the rule and the format. Target against matrix:
//! `bridge/src/qemu_reference.rs` (`target_agrees_with_the_matrix`).

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "reference/table_045.rs"]
mod table_045;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use lohuwika_emu_bridge::Error;
use lohuwika_emu_bridge::matrix::{self, Function, Matrix};
use lohuwika_emu_bridge::module::PsramMode;
use lohuwika_emu_bridge::protocol::{Code, Mode, PinInfo, PinMapping, Pinmap, TargetInfo};
use table_045::{ESP32_REF, ESP32S3_REF, Reference};

fn builtin(chip: &str) -> Matrix {
    matrix::builtin(chip).unwrap().unwrap()
}

fn text(chip: &str) -> &'static str {
    matrix::builtin_text(chip).unwrap()
}

/// The built-in text with `from` replaced once by `to`; panics if absent.
fn changed(chip: &str, from: &str, to: &str) -> String {
    let text = text(chip);
    assert!(text.contains(from), "{from}");
    text.replacen(from, to, 1)
}

/// Code and text of the error of `text` as `<chip>.toml`.
fn refused(chip: &str, text: &str) -> (String, String) {
    let error = matrix::parse(&format!("{chip}.toml"), text).unwrap_err();
    (error.code().to_string(), error.to_string())
}

fn emu090(text: &str) -> (String, String) {
    ("EMU090".to_string(), text.to_string())
}

/// Line (1-based) of the first line equal to `line` after line `after`.
fn line_of(text: &str, line: &str, after: usize) -> usize {
    text.lines()
        .enumerate()
        .skip(after)
        .find(|(_, l)| *l == line)
        .map(|(i, _)| i + 1)
        .unwrap()
}

/// File `name` in a temp folder, unique per test process and `test`.
fn temp_file(test: &str, name: &str, text: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("lohuwika-emu-matrix-{}-{test}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, text).unwrap();
    path
}

/// Removes the file and its temp folder.
fn remove_temp(path: &Path) {
    fs::remove_file(path).unwrap();
    fs::remove_dir(path.parent().unwrap()).unwrap();
}

// ------------------------------------------------------------ R1, R3

#[test]
fn loads_both_chips() {
    // C1: GPIO counts of the datasheets (ESP32 v5.3 section 4.8.1, ESP32-S3
    // v2.2 "45 GPIOs").
    let esp32 = builtin("esp32");
    let s3 = builtin("esp32s3");
    assert_eq!(
        (esp32.chip.as_str(), esp32.name.as_str()),
        ("esp32", "ESP32")
    );
    assert_eq!(
        (s3.chip.as_str(), s3.name.as_str()),
        ("esp32s3", "ESP32-S3")
    );
    assert_eq!((esp32.gpio_count, esp32.gpios.len()), (34, 34));
    assert_eq!((s3.gpio_count, s3.gpios.len()), (45, 45));

    let m = &esp32.memory;
    assert_eq!(
        (
            m.sram_kib,
            m.rom_kib,
            m.rtc_fast_kib,
            m.rtc_slow_kib,
            m.efuse_bits,
            m.psram_map_mib
        ),
        (520, 448, 8, 8, 1024, 4)
    );
    let m = &s3.memory;
    assert_eq!(
        (
            m.sram_kib,
            m.rom_kib,
            m.rtc_fast_kib,
            m.rtc_slow_kib,
            m.efuse_bits,
            m.psram_map_mib
        ),
        (512, 384, 8, 8, 4096, 32)
    );
    for matrix in [&esp32, &s3] {
        let s = &matrix.storage;
        assert_eq!(
            (
                s.kind.as_str(),
                s.sector_bytes,
                s.entry_bytes,
                s.entries_per_page,
                s.eeprom
            ),
            ("nvs-flash", 4096, 32, 126, false)
        );
        assert_eq!(s.default_partition_bytes, 6 * 4096);
        assert_eq!(matrix.adc.units, 2);
        assert_eq!(matrix.adc.atten.len(), 4);
    }
    assert_eq!((esp32.adc.min_bits, esp32.adc.max_bits), (9, 12));
    assert_eq!((s3.adc.min_bits, s3.adc.max_bits), (12, 12));
    assert_eq!(
        (
            esp32.ledc.channels,
            esp32.ledc.timers,
            esp32.ledc.max_duty_bits
        ),
        (16, 8, 20)
    );
    assert_eq!(
        (s3.ledc.channels, s3.ledc.timers, s3.ledc.max_duty_bits),
        (8, 4, 14)
    );
    let a = &esp32.adc.atten[3];
    assert_eq!((a.atten, a.min_mv, a.max_mv), (3, 150, 2450));
    let a = &s3.adc.atten[3];
    assert_eq!((a.atten, a.min_mv, a.max_mv), (3, 0, 2900));
}

#[test]
fn pins_and_functions_of_the_datasheets() {
    let esp32 = builtin("esp32");
    assert_eq!(
        esp32.pins_with(Function::InputOnly),
        (34..=39).collect::<Vec<_>>()
    );
    assert_eq!(esp32.pins_with(Function::Dac), [25, 26]);
    assert_eq!(esp32.pins_with(Function::Psram), [16, 17]);
    assert_eq!(
        esp32.pins_with(Function::SpiMem),
        (6..=11).collect::<Vec<_>>()
    );
    let gpio0 = esp32.gpio(0).unwrap();
    assert_eq!(gpio0.adc.map(|a| (a.unit, a.channel)), Some((2, 1)));
    assert_eq!(gpio0.touch, Some(1));
    // Input-only pads: no pull, no output function, but UART RX and MISO.
    let gpio36 = esp32.gpio(36).unwrap();
    assert_eq!(
        gpio36.functions,
        [
            Function::Input,
            Function::InputOnly,
            Function::UartRx,
            Function::SpiIn,
            Function::Adc
        ]
    );
    let s3 = builtin("esp32s3");
    assert!(s3.pins_with(Function::InputOnly).is_empty());
    assert!(s3.pins_with(Function::Dac).is_empty());
    assert_eq!(
        s3.pins_with(Function::OctalPsram),
        (33..=37).collect::<Vec<_>>()
    );
    assert_eq!(
        s3.gpio(20).unwrap().adc.map(|a| (a.unit, a.channel)),
        Some((2, 9))
    );
    for g in &s3.gpios {
        for f in [
            Function::PullUp,
            Function::OpenDrain,
            Function::Pwm,
            Function::I2c,
        ] {
            assert!(g.has(f), "GPIO{} {f}", g.gpio);
        }
    }
    // Cells for emu#079: every function of every pin, attributes included.
    assert_eq!(
        esp32.cells().len(),
        esp32.gpios.iter().map(|g| g.functions.len()).sum::<usize>()
    );
    assert!(esp32.cells().contains(&(36, Function::Adc)));
    assert!(!esp32.cells().contains(&(36, Function::Output)));
    assert!(Function::Strapping.is_attribute() && !Function::Pwm.is_attribute());
}

#[test]
fn modules_mark_their_pins() {
    let esp32 = builtin("esp32");
    let wroom = esp32.module("esp32-wroom-32e-n4r2").unwrap();
    assert_eq!((wroom.psram_mib, wroom.psram_mode), (2, PsramMode::Quad));
    assert_eq!(wroom.reserved(6), Some("flash"));
    assert_eq!(wroom.reserved(16), Some("PSRAM"));
    assert_eq!(wroom.reserved(17), None);
    assert_eq!(wroom.not_led_out, [37, 38]);
    let wrover = esp32.module("esp32-wrover-e-n8r8").unwrap();
    assert_eq!(wrover.reserved(17), Some("PSRAM"));
    let s3 = builtin("esp32s3");
    assert_eq!(s3.module("esp32-s3-mini-1-n8").unwrap().reserved(26), None);
    assert_eq!(
        s3.module("esp32-s3-mini-1-n4r2").unwrap().reserved(26),
        Some("PSRAM")
    );
    let octal = s3.module("esp32-s3-wroom-1-n16r8").unwrap();
    assert_eq!(octal.psram_pins, [26, 33, 34, 35, 36, 37]);
    assert!(esp32.module("esp32-s3-wroom-1-n8").is_none());
}

#[test]
fn modules_are_those_of_the_module_table() {
    // Every module of `bridge/data/esp32-modules.txt`, same sizes, and no
    // other.
    for chip in matrix::CHIPS {
        let matrix = builtin(chip);
        let table: Vec<_> = lohuwika_emu_bridge::module::modules()
            .iter()
            .filter(|m| m.chip == chip)
            .collect();
        assert_eq!(table.len(), matrix.modules.len(), "{chip}");
        for m in table {
            let entry = matrix.module(&m.name).unwrap();
            assert_eq!(
                (entry.flash_mib, entry.psram_mib, entry.psram_mode),
                (m.flash_mib, m.psram_mib, m.psram_mode),
                "{}",
                m.name
            );
            assert_eq!(m.sram_kib, matrix.memory.sram_kib, "{}", m.name);
        }
    }
}

#[test]
fn missing_pin_refused() {
    // C2: GPIO20 is not a pad of the ESP32; a pinmap with it is `P0002`,
    // the pads of the matrix are accepted.
    let esp32 = builtin("esp32");
    assert!(esp32.gpio(20).is_none());
    let info = TargetInfo {
        id: "esp32".to_string(),
        name: esp32.name.clone(),
        resolution_ps: 1,
        pins: esp32
            .gpios
            .iter()
            .map(|g| PinInfo {
                name: g.name(),
                modes: if g.has(Function::Output) {
                    vec![Mode::Out, Mode::In]
                } else {
                    vec![Mode::In]
                },
            })
            .collect(),
    };
    let pinmap = |pin: &str| Pinmap {
        target: "esp32".to_string(),
        pins: vec![PinMapping {
            pin: pin.to_string(),
            node: "n".to_string(),
            mode: "out".to_string(),
            thresholds: None,
        }],
    };
    let error = pinmap("GPIO20")
        .check(std::slice::from_ref(&info))
        .unwrap_err();
    assert_eq!(
        (error.code, error.text.as_str()),
        (Code::P0002, "unknown pin 'GPIO20' for target 'esp32'")
    );
    assert!(pinmap("GPIO21").check(std::slice::from_ref(&info)).is_ok());
    assert!(pinmap("GPIO19").check(std::slice::from_ref(&info)).is_ok());
}

#[test]
fn valid_file_loads_from_disk() {
    // C5: `load` of a copy gives the built-in matrix.
    for chip in matrix::CHIPS {
        let path = temp_file("load", &format!("{chip}.toml"), text(chip));
        let loaded = matrix::load(&path).unwrap();
        remove_temp(&path);
        assert_eq!(loaded, builtin(chip));
    }
}

#[test]
fn unreadable_file_is_emu090() {
    let path = Path::new("no-such-dir").join("esp32.toml");
    let error = matrix::load(&path).unwrap_err();
    assert_eq!(error.code(), "EMU090");
    assert!(
        error
            .to_string()
            .starts_with("matrix esp32.toml: file: cannot read: "),
        "{error}"
    );
}

// ------------------------------------------------------------ R2

#[test]
fn every_entry_has_source() {
    // C3: every entry cites a defined source with a section or symbol;
    // every source is a datasheet with version or an ESP-IDF file with tag.
    for chip in matrix::CHIPS {
        let m = builtin(chip);
        let mut cited: Vec<&str> = vec![&m.source, &m.memory.source, &m.storage.source];
        cited.extend([m.adc.source.as_str(), m.ledc.source.as_str()]);
        cited.extend(m.adc.atten.iter().map(|a| a.source.as_str()));
        cited.extend(m.uarts.iter().map(|u| u.source.as_str()));
        cited.extend(m.modules.iter().map(|x| x.source.as_str()));
        cited.extend(m.gpios.iter().map(|g| g.source.as_str()));
        cited.extend(m.function_sources.iter().map(|(_, s)| s.as_str()));
        assert_eq!(
            cited.len(),
            5 + m.adc.atten.len()
                + m.uarts.len()
                + m.modules.len()
                + m.gpios.len()
                + m.function_sources.len()
        );
        let used: BTreeSet<Function> = m.cells().into_iter().map(|(_, f)| f).collect();
        for f in &used {
            assert!(m.function_source(*f).is_some(), "{chip} {f}");
        }
        let mut ids = BTreeSet::new();
        for source in &cited {
            for reference in source.split(';') {
                let (id, place) = reference.trim().split_once(' ').unwrap();
                assert!(!place.trim().is_empty(), "{chip}: {reference}");
                ids.insert(id.to_string());
            }
        }
        for s in &m.sources {
            assert!(ids.contains(&s.id), "{chip}: source {} not cited", s.id);
            let document = s.title.is_some() && s.version.is_some();
            let code = s.file.is_some() && s.tag.as_deref() == Some("ESP-IDF v6.1.1");
            assert!(document != code, "{chip}: {}", s.id);
        }
    }
}

#[test]
fn entry_without_source_rejected() {
    // C4: one `[[gpio]]` without `source` (temp copy of the file).
    let text = text("esp32");
    let start = line_of(text, "gpio = 4", 0);
    let source = line_of(text, "source = \"ds 2.2 Table 2-1\"", start);
    let broken: String = text
        .lines()
        .enumerate()
        .filter(|(i, _)| i + 1 != source)
        .map(|(_, l)| format!("{l}\n"))
        .collect();
    let path = temp_file("no_source", "esp32.toml", &broken);
    let error = matrix::load(&path).unwrap_err();
    remove_temp(&path);
    assert_eq!(
        (error.code().to_string(), error.to_string()),
        emu090(&format!(
            "matrix esp32.toml: source: missing (line {})",
            start - 1
        ))
    );
    // Unknown source id, and a reference without section.
    let line = line_of(text, "[memory]", 0) + 7;
    let bad = changed(
        "esp32",
        "source = \"ds 4.1.2; ds 4.1.3;",
        "source = \"dsx 4.1.2; ds 4.1.3;",
    );
    assert_eq!(
        refused("esp32", &bad),
        emu090(&format!(
            "matrix esp32.toml: source: unknown source 'dsx' (line {line})"
        ))
    );
    let bad = changed(
        "esp32",
        "source = \"ds 4.1.2; ds 4.1.3;",
        "source = \"ds; ds 4.1.3;",
    );
    assert_eq!(
        refused("esp32", &bad),
        emu090(&format!(
            "matrix esp32.toml: source: 'ds' names no section or symbol (line {line})"
        ))
    );
    let bad = changed("esp32", "version = \"v5.3\"\n", "");
    assert_eq!(
        refused("esp32", &bad).1,
        format!(
            "matrix esp32.toml: sources: ds needs title and version, or file and tag (line {})",
            line_of(text, "[sources.ds]", 0)
        )
    );
}

// ------------------------------------------------------------ R3

#[test]
fn unknown_function_rejected() {
    // C6
    let text = text("esp32");
    let line = line_of(text, "gpio = 4", 0) + 1;
    let bad = changed(
        "esp32",
        "\"spi-in\", \"adc\", \"touch\"]\nadc = [2, 0]",
        "\"spi-in\", \"adc\", \"pwmm\"]\nadc = [2, 0]",
    );
    assert_eq!(
        refused("esp32", &bad),
        emu090(&format!(
            "matrix esp32.toml: function: unknown pwmm (line {line})"
        ))
    );
    let bad = changed("esp32", "[function.pwm]", "[function.pwmm]");
    assert_eq!(
        refused("esp32", &bad),
        emu090(&format!(
            "matrix esp32.toml: function: unknown pwmm (line {})",
            line_of(text, "[function.pwm]", 0)
        ))
    );
}

#[test]
fn schema_errors_name_field_and_reason() {
    let text = text("esp32");
    let gpio4 = line_of(text, "gpio = 4", 0) - 1;
    let gpio34 = line_of(text, "gpio = 34", 0) - 1;
    for (from, to, want) in [
        (
            "schema = 1",
            "schema = 2",
            "schema: unsupported 2, expected 1 (line 10)".to_string(),
        ),
        (
            "gpio_count = 34",
            "gpio_count = 35",
            "gpio_count: 35 given, 34 [[gpio]] entries (line 13)".to_string(),
        ),
        (
            "gpio = 35",
            "gpio = 34",
            format!(
                "gpio: duplicate GPIO34 (line {})",
                line_of(text, "gpio = 35", 0) - 1
            ),
        ),
        (
            "[memory]\n",
            "[memory]\nram = 1\n",
            format!(
                "ram: unknown key (line {})",
                line_of(text, "[memory]", 0) + 1
            ),
        ),
        (
            "sram_kib = 520\n",
            "",
            format!("sram_kib: missing (line {})", line_of(text, "[memory]", 0)),
        ),
        (
            "sram_kib = 520",
            "sram_kib = \"520\"",
            format!(
                "sram_kib: expected integer, got string (line {})",
                line_of(text, "[memory]", 0) + 1
            ),
        ),
        (
            "kind = \"nvs-flash\"",
            "kind = \"eeprom\"",
            format!(
                "kind: unknown eeprom (line {})",
                line_of(text, "[storage]", 0) + 1
            ),
        ),
        (
            "functions = [\"input\", \"input-only\", \"uart-rx\", \"spi-in\", \"adc\"]\nadc = [1, 6]",
            "functions = [\"input\", \"input-only\", \"output\", \"uart-rx\", \"spi-in\", \"adc\"]\nadc = [1, 6]",
            format!("functions: GPIO34 is input-only and has output (line {gpio34})"),
        ),
        (
            "\"adc\", \"touch\"]\nadc = [2, 0]",
            "\"touch\"]\nadc = [2, 0]",
            format!("adc: GPIO4 has a channel but no adc (line {gpio4})"),
        ),
        (
            "adc = [2, 0]",
            "adc = [3, 0]",
            "adc: GPIO4 names a unit the chip does not have".to_string(),
        ),
        (
            "adc = [2, 0]",
            "adc = [2, 1]",
            format!("adc: GPIO4 repeats the channel of another GPIO (line {gpio4})"),
        ),
        (
            "tx = 1\n",
            "tx = 36\n",
            format!(
                "uart: UART0 pin GPIO36 has no uart-tx (line {})",
                line_of(text, "uart = 0", 0) - 1
            ),
        ),
        (
            "psram_pins = [16]",
            "psram_pins = [20]",
            format!(
                "psram_pins: esp32-wroom-32e-n4r2: GPIO20 is not a pad of the chip (line {})",
                line_of(text, "name = \"esp32-wroom-32e-n4r2\"", 0) - 1
            ),
        ),
        (
            "schema = 1",
            "schema = 1.0",
            "syntax: unexpected text after the value (line 10)".to_string(),
        ),
    ] {
        assert_eq!(
            refused("esp32", &changed("esp32", from, to)),
            emu090(&format!("matrix esp32.toml: {want}")),
            "{from}"
        );
    }
}

// ------------------------------------------------------------ R4

/// Differences between the emu#045 table and the matrix, per pin and
/// function. Empty: they agree.
fn table_differences(reference: &Reference, matrix: &Matrix) -> Vec<String> {
    let all: Vec<u32> = reference.gpios.to_vec();
    let outputs: Vec<u32> = all
        .iter()
        .copied()
        .filter(|g| !reference.input_only.contains(g))
        .collect();
    let lists: [(&[u32], Function); 10] = [
        (&all, Function::Input),
        (&outputs, Function::Output),
        (reference.input_only, Function::InputOnly),
        (reference.adc, Function::Adc),
        (reference.dac, Function::Dac),
        (reference.touch, Function::Touch),
        (reference.strapping, Function::Strapping),
        (reference.flash_bus, Function::SpiMem),
        (reference.psram_quad, Function::Psram),
        (reference.psram_octal, Function::OctalPsram),
    ];
    let mut out = Vec::new();
    let pads: BTreeSet<u32> = matrix.gpios.iter().map(|g| g.gpio).collect();
    for gpio in pads.symmetric_difference(&all.iter().copied().collect()) {
        let side = if pads.contains(gpio) {
            "matrix"
        } else {
            "045 table"
        };
        out.push(format!(
            "{} GPIO{gpio}: pad only in the {side}",
            reference.chip
        ));
    }
    for (list, function) in &lists {
        let want: BTreeSet<u32> = list.iter().copied().collect();
        let got: BTreeSet<u32> = matrix.pins_with(*function).into_iter().collect();
        for gpio in want.difference(&got) {
            out.push(format!(
                "{} GPIO{gpio}: {function}: in the 045 table, not in the matrix",
                reference.chip
            ));
        }
        for gpio in got.difference(&want) {
            out.push(format!(
                "{} GPIO{gpio}: {function}: in the matrix, not in the 045 table",
                reference.chip
            ));
        }
    }
    let uarts: Vec<(u32, u32)> = matrix.uarts.iter().map(|u| (u.tx, u.rx)).collect();
    if uarts != reference.uart {
        out.push(format!(
            "{}: UART pins {uarts:?} in the matrix, {:?} in the 045 table",
            reference.chip, reference.uart
        ));
    }
    out
}

#[test]
fn agrees_with_045_table() {
    // C7
    for reference in [&ESP32_REF, &ESP32S3_REF] {
        assert_eq!(
            table_differences(reference, &builtin(reference.chip)),
            Vec::<String>::new()
        );
    }
}

#[test]
fn matrix_detects_table_difference() {
    // C8: one removed function in a temp copy is found with pin and
    // function; also an extra one, a missing pad and other UART pins.
    let removed = changed(
        "esp32",
        "\"adc\", \"touch\"]\nadc = [2, 0]\ntouch = 0",
        "\"adc\"]\nadc = [2, 0]",
    );
    let path = temp_file("table", "esp32.toml", &removed);
    let matrix = matrix::load(&path).unwrap();
    remove_temp(&path);
    assert_eq!(
        table_differences(&ESP32_REF, &matrix),
        ["esp32 GPIO4: touch: in the 045 table, not in the matrix"]
    );
    let added = changed(
        "esp32s3",
        "\"spi-in\"]\nsource",
        "\"spi-in\", \"strapping\"]\nsource",
    );
    let matrix = matrix::parse("esp32s3.toml", &added).unwrap();
    assert_eq!(
        table_differences(&ESP32S3_REF, &matrix),
        ["esp32s3 GPIO21: strapping: in the matrix, not in the 045 table"]
    );
    let uart = changed("esp32", "tx = 17\nrx = 16", "tx = 16\nrx = 17");
    let matrix = matrix::parse("esp32.toml", &uart).unwrap();
    assert_eq!(
        table_differences(&ESP32_REF, &matrix),
        [
            "esp32: UART pins [(1, 3), (10, 9), (16, 17)] in the matrix, [(1, 3), (10, 9), (17, 16)] in the 045 table"
        ]
    );
    let mut fewer = builtin("esp32");
    fewer.gpios.retain(|g| g.gpio != 21);
    assert_eq!(
        table_differences(&ESP32_REF, &fewer),
        [
            "esp32 GPIO21: pad only in the 045 table",
            "esp32 GPIO21: input: in the 045 table, not in the matrix",
            "esp32 GPIO21: output: in the 045 table, not in the matrix",
        ]
    );
}

// ------------------------------------------------------------ R5

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs")
}

fn read_doc(name: &str) -> String {
    fs::read_to_string(docs().join(name)).unwrap()
}

#[test]
fn docs_name_the_rule_and_the_format() {
    // C9: the support rule in TESTING.md, the format in chip-matrix.md
    // with every function name, top-level key and the error code.
    let testing = read_doc("TESTING.md");
    assert!(
        testing.contains(
            "A new chip counts as supported only with a matrix file \
             `bridge/data/matrix/<chip>.toml` and green emu#079 and emu#080 tests"
        ),
        "rule missing in TESTING.md"
    );
    assert!(testing.contains("(chip-matrix.md)"));
    let format = read_doc("chip-matrix.md");
    for f in Function::ALL {
        assert!(format.contains(&format!("`{f}`")), "{f}");
    }
    for key in [
        "schema",
        "chip",
        "gpio_count",
        "[sources.<id>]",
        "[function.<name>]",
        "[[gpio]]",
        "[memory]",
        "[storage]",
        "[adc]",
        "[[adc.atten]]",
        "[ledc]",
        "[[uart]]",
        "[[module]]",
        "not_led_out",
        "EMU090",
    ] {
        assert!(format.contains(key), "{key}");
    }
}

/// GitHub heading anchor.
fn slug(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// Broken relative links and anchors in `markdown`, paths relative to
/// `base`. Web links are not fetched.
fn broken_links(markdown: &str, base: &Path) -> Vec<String> {
    let anchors = |text: &str| -> Vec<String> {
        text.lines()
            .filter_map(|l| l.strip_prefix('#'))
            .map(|l| slug(l.trim_start_matches('#')))
            .collect()
    };
    let mut broken = Vec::new();
    let mut in_code = false;
    for line in markdown.lines() {
        if line.starts_with("```") {
            in_code = !in_code;
        }
        if in_code {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("](") {
            let after = &rest[start + 2..];
            let Some(end) = after.find(')') else { break };
            let target = &after[..end];
            rest = &after[end..];
            if target.starts_with("http://") || target.starts_with("https://") {
                continue;
            }
            let (file, anchor) = target.split_once('#').unwrap_or((target, ""));
            let text = if file.is_empty() {
                markdown.to_string()
            } else {
                let path = base.join(file);
                if !path.exists() {
                    broken.push(target.to_string());
                    continue;
                }
                if anchor.is_empty() {
                    continue;
                }
                fs::read_to_string(path).unwrap_or_default()
            };
            if !anchors(&text).contains(&anchor.to_string()) {
                broken.push(target.to_string());
            }
        }
    }
    broken
}

#[test]
fn links_in_matrix_docs_are_valid() {
    // C10 positive.
    for doc in ["chip-matrix.md", "TESTING.md"] {
        assert_eq!(
            broken_links(&read_doc(doc), &docs()),
            Vec::<String>::new(),
            "{doc}"
        );
    }
}

#[test]
fn link_check_finds_a_broken_link() {
    // C10 negative: a temp copy with a missing file and a missing anchor.
    let text = read_doc("chip-matrix.md")
        + "\nSee [gone](no-such-file.md), [anchor](#no-such-section) and [ok](TESTING.md).\n";
    let path = temp_file("links", "chip-matrix.md", &text);
    let copy = fs::read_to_string(&path).unwrap();
    remove_temp(&path);
    assert_eq!(
        broken_links(&copy, &docs()),
        ["no-such-file.md", "#no-such-section"]
    );
}

#[test]
fn error_is_emu090() {
    let error = Error::Matrix {
        text: "matrix x.toml: chip: missing".to_string(),
    };
    assert_eq!(
        (error.code(), error.to_string().as_str()),
        ("EMU090", "matrix x.toml: chip: missing")
    );
}
