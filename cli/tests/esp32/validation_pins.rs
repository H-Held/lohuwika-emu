// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#045 through `lohuwika-emu serve` (QEMU): the pins and modes the
//! endpoint offers in `hello`, for the bare chip (no `--module`) and for
//! every module of `bridge/data/esp32-modules.txt`, and the errors for pins
//! the chip does not have or cannot drive. The datasheet reference itself:
//! `bridge/src/qemu_reference.rs` (fast unit tests). Firmware: `blink` of
//! both chips (`scripts/build-examples-esp32.sh`).

#[cfg(target_os = "linux")]
mod speed_medium {
    use std::collections::BTreeMap;
    use std::process::Child;
    use std::time::Duration;

    use crate::client::Client;
    use crate::common::{finish, read_listening, spawn_in};
    use lohuwika_emu_bridge::matrix;
    use lohuwika_emu_bridge::module::{Module, PsramMode, modules};
    use lohuwika_emu_bridge::protocol::{Encoding, Mode};

    const STEP: Duration = Duration::from_secs(10);

    type Pins = BTreeMap<String, Vec<&'static str>>;

    fn firmware(chip: &str) -> String {
        format!("downloads/examples/{chip}/blink.bin")
    }

    fn serve(chip: &str, module: Option<&str>) -> (Child, Client) {
        let firmware = firmware(chip);
        let mut args = vec![
            "serve",
            "--target",
            chip,
            "--firmware",
            firmware.as_str(),
            "--encoding",
            "json",
        ];
        if let Some(module) = module {
            args.extend(["--module", module]);
        }
        let mut child = spawn_in(&crate::root(), &args);
        let Ok(spec) = read_listening(&mut child) else {
            let (code, _, stderr) = finish(child);
            panic!("serve did not start (exit {code:?}): {stderr}");
        };
        (child, Client::connect(&spec, Encoding::Json))
    }

    /// Pin name -> offered modes ("out", "in", "adc") from `hello`.
    fn offered(chip: &str, module: Option<&str>) -> Pins {
        let (child, mut client) = serve(chip, module);
        let hello = client.hello_with(&[]);
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{module:?}: {stderr}");
        let targets = hello.targets.unwrap();
        let target = targets.iter().find(|t| t.id == chip).unwrap();
        target
            .pins
            .iter()
            .map(|pin| {
                let modes = pin.modes.iter().map(|m| Mode::as_str(*m)).collect();
                (pin.name.clone(), modes)
            })
            .collect()
    }

    fn gpios(pins: &Pins) -> Vec<u32> {
        let mut out: Vec<u32> = pins
            .keys()
            .filter_map(|p| p.strip_prefix("GPIO")?.parse().ok())
            .collect();
        out.sort_unstable();
        out
    }

    #[test]
    fn hello_lists_the_datasheet_pins_of_the_bare_chip() {
        // Same reference as qemu_reference.rs, here as the engine sees it.
        let esp32 = offered("esp32", None);
        // TC-078-1: without GPIO20 (ESP32 Series Datasheet v5.3, Table 2-1).
        let mut want: Vec<u32> = (0..=19).collect();
        want.extend([21, 22, 23, 25, 26, 27]);
        want.extend(32..=39);
        assert_eq!(gpios(&esp32), want);
        for gpio in 34..=39 {
            let modes = &esp32[&format!("GPIO{gpio}")];
            assert_eq!(modes, &["in", "adc"], "GPIO{gpio}");
        }
        // emu#046 (TC-046-1): every GPIO offers `in`; GPIO2 was `out` only.
        // TC-047-3: and `adc` on every channel of ADC1 and ADC2 (emu#047).
        assert_eq!(esp32["GPIO2"], ["out", "in", "adc"]);
        assert_eq!(esp32["GPIO3"], ["out", "in"]);
        // TC-048-3: `EN` (emu#048).
        assert_eq!(esp32["EN"], ["in"]);

        let s3 = offered("esp32s3", None);
        let mut want: Vec<u32> = (0..=21).collect();
        want.extend(26..=48);
        assert_eq!(gpios(&s3), want);
        assert_eq!(s3["EN"], ["in"]);
        for strap in ["GPIO0", "GPIO45", "GPIO46"] {
            assert_eq!(s3[strap], ["out", "in"], "{strap}");
        }
        assert_eq!(s3["GPIO3"], ["out", "in", "adc"]);
        for (pin, modes) in esp32.iter().chain(s3.iter()) {
            assert!(modes.contains(&"in"), "{pin}: {modes:?}");
        }
        // TC-047-3: `adc` on the ADC channels of the datasheet, nowhere else.
        let adc = |pins: &Pins| {
            let mut with = pins.clone();
            with.retain(|_, modes| modes.contains(&"adc"));
            gpios(&with)
        };
        let mut want = vec![0, 2, 4, 12, 13, 14, 15, 25, 26, 27];
        want.extend(32..=39);
        assert_eq!(adc(&esp32), want);
        assert_eq!(adc(&s3), (1..=20).collect::<Vec<u32>>());
    }

    #[test]
    fn missing_and_input_only_pins_are_refused() {
        // Negative: P0002 for pads the chip lacks, P0010 for `out` on an
        // input-only pad. One session per case: the error ends it.
        for (chip, pin, code, text) in [
            (
                "esp32",
                "GPIO20",
                "P0002",
                "unknown pin 'GPIO20' for target 'esp32'",
            ),
            (
                "esp32",
                "GPIO24",
                "P0002",
                "unknown pin 'GPIO24' for target 'esp32'",
            ),
            (
                "esp32",
                "GPIO40",
                "P0002",
                "unknown pin 'GPIO40' for target 'esp32'",
            ),
            (
                "esp32s3",
                "GPIO22",
                "P0002",
                "unknown pin 'GPIO22' for target 'esp32s3'",
            ),
            (
                "esp32s3",
                "GPIO49",
                "P0002",
                "unknown pin 'GPIO49' for target 'esp32s3'",
            ),
            (
                "esp32",
                "GPIO35",
                "P0010",
                "invalid value for 'pin' in 'pinmap': GPIO35 is input-only on esp32",
            ),
        ] {
            let (child, mut client) = serve(chip, None);
            client.hello_with(&[]);
            client.pinmap_modes(chip, &[(pin, "out")]);
            let (got_code, got) = client.expect_error(STEP);
            assert_eq!(
                (got_code.as_str(), got.as_str()),
                (code, text),
                "{chip} {pin}"
            );
            let (exit, _, _) = finish(child);
            assert_eq!(exit, Some(1), "{chip} {pin}");
        }
    }

    #[test]
    fn every_module_starts_and_lists_the_chip_pins() {
        // Module against bare chip: each module of the table starts with the
        // blink image. TC-049-2: the pins the module uses for flash and PSRAM
        // offer no mode (emu#049); the rest of the list is the chip's.
        let bare = [
            ("esp32", offered("esp32", None)),
            ("esp32s3", offered("esp32s3", None)),
        ];
        for module in modules() {
            let (_, bare_pins) = bare.iter().find(|(c, _)| *c == module.chip).unwrap();
            let mut want = bare_pins.clone();
            // TC-085-1: pads without a module pin (`not_led_out` of the
            // chip matrix, module datasheets) offer no mode either.
            let matrix = matrix::builtin(module.chip).unwrap().unwrap();
            let entry = matrix.module(&module.name).unwrap();
            for gpio in taken(module).into_iter().chain(entry.not_led_out.clone()) {
                want.insert(format!("GPIO{gpio}"), Vec::new());
            }
            let pins = offered(module.chip, Some(&module.name));
            assert_eq!(pins, want, "{}", module.name);
        }
    }

    /// GPIOs the flash and PSRAM of the module use (module datasheets).
    /// TC-078-2: per module: ESP32-WROOM-32E PSRAM only on GPIO16, WROVER-E
    /// on GPIO16 and GPIO17; ESP32-S3 GPIO26 (SPICS1) only with PSRAM.
    fn taken(module: &Module) -> Vec<u32> {
        let wrover = module.name.starts_with("esp32-wrover");
        match (module.chip, module.psram_mode) {
            ("esp32", PsramMode::None) => (6..=11).collect(),
            ("esp32", _) if wrover => (6..=11).chain([16, 17]).collect(),
            ("esp32", _) => (6..=11).chain([16]).collect(),
            (_, PsramMode::None) => (27..=32).collect(),
            (_, PsramMode::Octal) => (26..=37).collect(),
            _ => (26..=32).collect(),
        }
    }

    #[test]
    fn pins_of_the_module_are_refused_with_the_reason() {
        // emu#049: every mode; the same pin works where it is free.
        for (chip, module, pin, part) in [
            ("esp32", "esp32-wroom-32e-n4", "GPIO6", "flash"),
            ("esp32", "esp32-wrover-e-n4r8", "GPIO16", "PSRAM"),
            ("esp32", "esp32-wrover-e-n4r8", "GPIO17", "PSRAM"),
            ("esp32", "esp32-wroom-32e-n4r2", "GPIO16", "PSRAM"),
            ("esp32s3", "esp32-s3-wroom-1-n8r2", "GPIO26", "PSRAM"),
            ("esp32s3", "esp32-s3-wroom-1-n8", "GPIO27", "flash"),
            ("esp32s3", "esp32-s3-wroom-1-n8r8", "GPIO35", "PSRAM"),
        ] {
            for mode in ["out", "in"] {
                let (child, mut client) = serve(chip, Some(module));
                client.hello_with(&[]);
                client.pinmap_modes(chip, &[("GPIO2", "out"), (pin, mode)]);
                let (code, text) = client.expect_error(STEP);
                assert_eq!(code, "P0010", "{module} {pin} {mode}");
                assert_eq!(
                    text,
                    format!(
                        "invalid value for 'pin' in 'pinmap': {pin} is used by the {part} \
                         of module '{module}'"
                    )
                );
                let (exit, _, _) = finish(child);
                assert_eq!(exit, Some(1), "{module} {pin} {mode}");
            }
        }
        for (chip, module, pin) in [
            ("esp32", None, "GPIO6"),
            ("esp32", Some("esp32-wroom-32e-n4"), "GPIO16"),
            // TC-078-2: free on these modules (module datasheets).
            ("esp32", Some("esp32-wroom-32e-n4r2"), "GPIO17"),
            ("esp32s3", Some("esp32-s3-mini-1-n8"), "GPIO26"),
            ("esp32s3", Some("esp32-s3-wroom-1-n8r2"), "GPIO35"),
        ] {
            let (child, mut client) = serve(chip, module);
            client.hello_with(&[]);
            client.pinmap_modes(chip, &[(pin, "out")]);
            client.advance(1_000_000).unwrap();
            client.bye();
            let (exit, _, stderr) = finish(child);
            assert_eq!(exit, Some(0), "{module:?} {pin}: {stderr}");
        }
    }

    #[test]
    fn pads_without_module_pin_offer_no_mode() {
        // emu#085 C1: `not_led_out` of the chip matrix offers no mode; the
        // input-only pads next to them keep `in` (and `adc`).
        let pins = offered("esp32", Some("esp32-wroom-32e-n4"));
        for pin in ["GPIO37", "GPIO38"] {
            assert_eq!(pins[pin], Vec::<&str>::new(), "{pin}");
        }
        for pin in ["GPIO36", "GPIO39"] {
            assert!(pins[pin].contains(&"in"), "{pin}: {:?}", pins[pin]);
        }
    }

    #[test]
    fn pads_without_module_pin_are_refused() {
        // emu#085 C2: every mode; P0010 with the module name, exit code 1.
        for (chip, module, pin, mode) in [
            ("esp32", "esp32-wroom-32e-n4", "GPIO37", "in"),
            ("esp32", "esp32-wrover-e-n4r8", "GPIO38", "in"),
            ("esp32s3", "esp32-s3-wroom-1-n8", "GPIO33", "out"),
            ("esp32s3", "esp32-s3-wroom-1-n8r2", "GPIO34", "in"),
            ("esp32s3", "esp32-s3-wroom-1-n4", "GPIO26", "out"),
        ] {
            let (child, mut client) = serve(chip, Some(module));
            client.hello_with(&[]);
            client.pinmap_modes(chip, &[("GPIO2", "out"), (pin, mode)]);
            let (code, text) = client.expect_error(STEP);
            assert_eq!(code, "P0010", "{module} {pin} {mode}");
            assert_eq!(
                text,
                format!(
                    "invalid value for 'pin' in 'pinmap': {pin} has no pin on module '{module}'"
                )
            );
            let (exit, _, _) = finish(child);
            assert_eq!(exit, Some(1), "{module} {pin} {mode}");
        }
    }

    #[test]
    fn pads_with_a_pin_on_the_module_still_work() {
        // emu#085 C3: without `--module`, and on modules that bring the pad
        // out (ESP32-S3-MINI-1 datasheet v1.7, Table 3-1).
        for (chip, module, pin, mode) in [
            ("esp32", None, "GPIO37", "in"),
            ("esp32s3", None, "GPIO33", "out"),
            ("esp32s3", Some("esp32-s3-mini-1-n8"), "GPIO26", "out"),
            ("esp32s3", Some("esp32-s3-mini-1-n8"), "GPIO33", "out"),
            ("esp32s3", Some("esp32-s3-mini-1-n4r2"), "GPIO34", "in"),
        ] {
            let (child, mut client) = serve(chip, module);
            client.hello_with(&[]);
            client.pinmap_modes(chip, &[(pin, mode)]);
            client.advance(1_000_000).unwrap();
            client.bye();
            let (exit, _, stderr) = finish(child);
            assert_eq!(exit, Some(0), "{module:?} {pin}: {stderr}");
        }
    }

    #[test]
    fn module_of_the_other_chip_is_emu042() {
        // Negative: ESP32-S3 module on the esp32 target.
        let firmware = firmware("esp32");
        let child = spawn_in(
            &crate::root(),
            &[
                "serve",
                "--target",
                "esp32",
                "--firmware",
                firmware.as_str(),
                "--module",
                "esp32-s3-wroom-1-n8",
            ],
        );
        let (code, stdout, stderr) = finish(child);
        assert_eq!((code, stdout.as_str()), (Some(1), ""));
        assert_eq!(
            stderr,
            "error EMU042: module 'esp32-s3-wroom-1-n8' is for esp32s3, not for target 'esp32'\n"
        );
    }
}
