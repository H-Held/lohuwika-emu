// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#047 on the `esp32` and `esp32s3` targets: the one-shot ADC reads the
//! node voltage of the engine. Module of `esp32.rs` (CI job `emulators`).
//! Firmware `examples/esp32-adc`: one line
//! `<unit> <attenuation> <code> <mV>` per conversion.

mod speed_medium {
    use std::cell::RefCell;
    use std::process::Child;
    use std::time::Duration;

    use crate::client::{Client, Got};
    use crate::common::{finish, read_listening, spawn_in};
    use lohuwika_emu_bridge::protocol::{ByeReason, Encoding, Message};

    const MS: u64 = 1_000_000_000;

    struct Chip {
        id: &'static str,
        tx: &'static str,
        /// Pins of ADC1 and ADC2 in the firmware.
        pins: [&'static str; 2],
    }

    const ESP32: Chip = Chip {
        id: "esp32",
        tx: "GPIO1",
        pins: ["GPIO34", "GPIO4"],
    };
    const ESP32S3: Chip = Chip {
        id: "esp32s3",
        tx: "GPIO43",
        pins: ["GPIO4", "GPIO11"],
    };

    fn serve(chip: &Chip, adc: &[&str]) -> (Child, Client) {
        let firmware = format!("downloads/examples/{}/adc.bin", chip.id);
        let mut child = spawn_in(
            &crate::root(),
            &[
                "serve",
                "--target",
                chip.id,
                "--firmware",
                &firmware,
                "--encoding",
                "json",
            ],
        );
        let Ok(spec) = read_listening(&mut child) else {
            let (code, _, stderr) = finish(child);
            panic!("serve did not start (exit {code:?}): {stderr}");
        };
        let mut client = Client::connect(&spec, Encoding::Json);
        client.hello_with(&["sample", "uart"]);
        let mut pins = vec![(chip.tx, "out")];
        pins.extend(adc.iter().map(|pin| (*pin, "adc")));
        client.pinmap_modes(chip.id, &pins);
        (child, client)
    }

    /// Samples (time, pin) and UART text up to `end`, horizons of `step`;
    /// `volts` answers.
    fn run(
        chip: &Chip,
        end: u64,
        step: u64,
        volts: &dyn Fn(&str) -> f64,
    ) -> (Vec<(u64, String)>, String) {
        let (child, mut client) = serve(chip, &chip.pins);
        client.no_drain();
        let (mut samples, mut text) = (Vec::new(), Vec::new());
        while client.accepted_time() < end {
            let until = (client.accepted_time() + step).min(end);
            for message in client.advance_answering(until, volts).unwrap() {
                match message {
                    Message::Sample { t, pin, .. } => samples.push((t, pin)),
                    Message::Uart(uart) => text.extend(uart.data),
                    _ => {}
                }
            }
        }
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!((code, stderr.as_str()), (Some(0), ""));
        (samples, String::from_utf8_lossy(&text).replace('\r', ""))
    }

    /// `(unit, attenuation, code, mV)` of the first eight result lines.
    fn results(text: &str) -> Vec<(u32, usize, i32, i32)> {
        let all: Vec<_> = text
            .lines()
            .filter_map(|line| {
                let n: Vec<i32> = line
                    .split(' ')
                    .map(str::parse)
                    .collect::<Result<_, _>>()
                    .ok()?;
                let [unit, atten, code, mv] = n[..] else {
                    return None;
                };
                Some((unit as u32, atten as usize, code, mv))
            })
            .take(8)
            .collect();
        assert_eq!(all.len(), 8, "{text}");
        all
    }

    /// Runs until the first eight results are out.
    fn first_results(chip: &Chip, adc1: f64, adc2: f64) -> Vec<(u32, usize, i32, i32)> {
        let volts = |pin: &str| if pin == chip.pins[0] { adc1 } else { adc2 };
        results(&run(chip, 90 * MS, 5 * MS, &volts).1)
    }

    /// mV per code of the attenuations 0 to 3 (ESP32).
    const ESP32_LSB: [f64; 4] = [0.24, 0.32, 0.44, 0.81];

    #[test]
    fn esp32_calibrated_readings_are_the_engine_voltage() {
        // Plan EMU-04: within 2 LSB after calibration (rounded to mV).
        for (adc1, adc2) in [(0.15, 0.9), (0.9, 0.15), (0.5, 0.5)] {
            for (unit, atten, code, mv) in first_results(&ESP32, adc1, adc2) {
                let want = if unit == 1 { adc1 } else { adc2 } * 1000.0;
                let off = (f64::from(mv) - want).abs();
                assert!(
                    off <= 2.0 * ESP32_LSB[atten] + 0.5,
                    "ADC{unit} attenuation {atten}: code {code}, {mv} mV, want {want} mV"
                );
            }
        }
    }

    #[test]
    fn esp32_bends_above_2450_mv_like_the_chip() {
        // The range above the datasheet's 2450 mV; own curve, so 15 mV.
        for volts in [2.6, 2.8, 3.0] {
            for (unit, atten, code, mv) in first_results(&ESP32, volts, volts) {
                if atten == 3 {
                    let off = (f64::from(mv) - volts * 1000.0).abs();
                    assert!(
                        off <= 15.0,
                        "ADC{unit}: code {code}, {mv} mV, want {volts} V"
                    );
                } else {
                    assert_eq!(code, 4095, "ADC{unit} attenuation {atten}");
                }
            }
        }
    }

    #[test]
    fn esp32s3_codes_follow_the_input_range() {
        // Ranges 950, 1250, 1750, 3100 mV; no calibration values in the eFuse.
        const RANGE: [f64; 4] = [0.95, 1.25, 1.75, 3.1];
        for (adc1, adc2) in [(0.3, 0.9), (0.9, 1.2)] {
            for (unit, atten, code, mv) in first_results(&ESP32S3, adc1, adc2) {
                let volts: f64 = if unit == 1 { adc1 } else { adc2 };
                let want = (volts / RANGE[atten] * 4095.0).min(4095.0);
                assert!(
                    (f64::from(code) - want).abs() <= 1.0,
                    "ADC{unit} attenuation {atten}: {code}, want {want}"
                );
                assert_eq!(mv, -1);
            }
        }
    }

    #[test]
    fn voltages_outside_the_range_give_the_end_codes() {
        // Negative: below ground and far above the supply.
        for chip in [&ESP32, &ESP32S3] {
            for (unit, atten, code, _) in first_results(chip, -0.3, 12.0) {
                let want = if unit == 1 { 0 } else { 4095 };
                assert_eq!(code, want, "{} ADC{unit} attenuation {atten}", chip.id);
            }
        }
    }

    #[test]
    fn width_and_conversion_time_follow_the_chip() {
        let half = |_: &str| 1.5;
        let (_, text) = run(&ESP32, 90 * MS, 5 * MS, &half);
        let twelve = results(&text)[3].2;
        assert!(
            text.contains(&format!("width9 {}\n", twelve >> 3)),
            "{text}"
        );
        // One read: at least the conversion (200 and 100 ksps), no more than
        // the driver around it.
        for (chip, least) in [(&ESP32, 5), (&ESP32S3, 10)] {
            let (_, text) = run(chip, 90 * MS, 5 * MS, &half);
            let read = text.lines().find_map(|l| l.strip_prefix("read "));
            let us: u32 = read.unwrap().parse().unwrap();
            assert!((least..least + 30).contains(&us), "{}: {us} us", chip.id);
        }
    }

    #[test]
    fn samples_do_not_depend_on_the_step_size() {
        // Each answer another voltage; same times, pins and text.
        for chip in [&ESP32, &ESP32S3] {
            let go = |step| {
                let next = RefCell::new(0.1);
                run(chip, 150 * MS, step, &|_| {
                    let mut v = next.borrow_mut();
                    *v = (*v + 0.07) % 1.0;
                    *v
                })
            };
            let (samples, text) = go(5 * MS);
            assert!(samples.len() >= 18, "{}: {samples:?}", chip.id);
            assert!(samples.windows(2).all(|w| w[0].0 < w[1].0));
            assert!(chip.pins.iter().all(|p| samples.iter().any(|s| s.1 == *p)));
            assert_eq!(go(1_300 * MS / 1000), (samples, text), "{}", chip.id);
        }
    }

    #[test]
    fn channel_without_node_is_emu012() {
        // Negative: the ADC2 pin is not mapped as `adc`.
        for chip in [&ESP32, &ESP32S3] {
            let (child, mut client) = serve(chip, &chip.pins[..1]);
            client.no_drain();
            // ADC1 is answered until the first ADC2 conversion ends the run.
            let (mut until, mut converted) = (5 * MS, 0);
            client.send(&Message::Advance { until });
            let error = loop {
                match client.recv(Duration::from_secs(10)) {
                    Got::Message(Message::Sample { id, t, pin }) => {
                        assert_eq!(pin, chip.pins[0]);
                        converted += 1;
                        let volts = 0.5;
                        client.send(&Message::Value { id, t, pin, volts });
                    }
                    Got::Message(Message::Stopped { at, .. }) => {
                        assert!(at < 100 * MS, "{}: no error", chip.id);
                        until = until.max(at + 5 * MS);
                        client.send(&Message::Advance { until });
                    }
                    Got::Message(Message::Uart(_)) => {}
                    Got::Message(Message::Bye(ByeReason::Error { code, text })) => {
                        break (code, text);
                    }
                    other => panic!("{other:?}"),
                }
            };
            let text = "EMU012: ADC channel 0 has no mapped node";
            assert_eq!(error, ("P0014".into(), format!("endpoint error: {text}")));
            assert!(converted >= 4, "{converted}");
            let (code, _, stderr) = finish(child);
            assert_eq!(code, Some(1));
            assert_eq!(
                stderr,
                format!(
                    "warning EMU012: ADC2 channel 0 is {}, not mapped with mode 'adc'\nerror {text}\n",
                    chip.pins[1]
                )
            );
        }
    }

    #[test]
    fn adc_on_another_pin_is_p0010() {
        // Negative: a pad without ADC channel, refused at `pinmap`.
        for (chip, pin) in [(&ESP32, "GPIO5"), (&ESP32S3, "GPIO21")] {
            let (child, mut client) = serve(chip, &[pin]);
            let (code, text) = client.expect_error(Duration::from_secs(5));
            assert_eq!(code, "P0010", "{text}");
            assert!(text.contains(pin), "{text}");
            assert_eq!(finish(child).0, Some(1));
        }
    }
}
