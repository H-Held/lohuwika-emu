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
    use lohuwika_emu_bridge::module::modules;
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
        let mut want: Vec<u32> = (0..=23).collect();
        want.extend([25, 26, 27]);
        want.extend(32..=39);
        assert_eq!(gpios(&esp32), want);
        for gpio in 34..=39 {
            let modes = &esp32[&format!("GPIO{gpio}")];
            assert_eq!(modes, &["in"], "GPIO{gpio}");
        }
        // emu#046 (TC-046-1): every GPIO offers `in`; GPIO2 was `out` only.
        assert_eq!(esp32["GPIO2"], ["out", "in"]);
        assert_eq!(esp32["GPIO3"], ["out", "in"]);
        assert!(!esp32.contains_key("EN"), "gap emu#048");

        let s3 = offered("esp32s3", None);
        let mut want: Vec<u32> = (0..=21).collect();
        want.extend(26..=48);
        assert_eq!(gpios(&s3), want);
        assert_eq!(s3["EN"], ["in"]);
        for strap in ["GPIO0", "GPIO3", "GPIO45", "GPIO46"] {
            assert_eq!(s3[strap], ["out", "in"], "{strap}");
        }
        for (pin, modes) in esp32.iter().chain(s3.iter()) {
            assert!(modes.contains(&"in"), "{pin}: {modes:?}");
        }
        // Gap emu#047: no pin offers `adc`.
        assert!(
            esp32
                .values()
                .chain(s3.values())
                .all(|m| !m.contains(&"adc"))
        );
    }

    #[test]
    fn missing_and_input_only_pins_are_refused() {
        // Negative: P0002 for pads the chip lacks, P0010 for `out` on an
        // input-only pad. One session per case: the error ends it.
        for (chip, pin, code, text) in [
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
        // blink image; the pin list is the chip's (gap emu#049: the flash
        // and PSRAM pins of the module are still offered).
        let bare = [
            ("esp32", offered("esp32", None)),
            ("esp32s3", offered("esp32s3", None)),
        ];
        for module in modules() {
            let (_, bare_pins) = bare.iter().find(|(c, _)| *c == module.chip).unwrap();
            let pins = offered(module.chip, Some(&module.name));
            assert_eq!(&pins, bare_pins, "{}", module.name);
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
