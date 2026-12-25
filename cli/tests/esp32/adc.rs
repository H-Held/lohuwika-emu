// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#047, emu#075 on the `esp32` and `esp32s3` targets: the ADC (one-shot,
//! DMA, next to Wi-Fi) reads the node voltage of the engine. Module of
//! `esp32.rs` (CI job `emulators`). Firmware `examples/esp32-adc`: one line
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
        serve_image(chip, "adc", &[], adc)
    }

    /// `serve` with the image `<image>.bin` and more `options`.
    fn serve_image(chip: &Chip, image: &str, options: &[&str], adc: &[&str]) -> (Child, Client) {
        let firmware = format!("downloads/examples/{}/{image}.bin", chip.id);
        let mut args = vec!["serve", "--target", chip.id, "--firmware", &firmware];
        args.extend(["--encoding", "json"]);
        args.extend(options);
        let mut child = spawn_in(&crate::root(), &args);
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
        run_served(serve(chip, &chip.pins), end, step, volts)
    }

    fn run_served(
        (child, mut client): (Child, Client),
        end: u64,
        step: u64,
        volts: &dyn Fn(&str) -> f64,
    ) -> (Vec<(u64, String)>, String) {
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

    /// Input ranges of the ESP32-S3 in V, as ESP-IDF documents them.
    const ESP32S3_RANGE: [f64; 4] = [0.95, 1.25, 1.75, 3.1];
    /// ESP-IDF cuts each term of its correction (three, at 12 dB five) to
    /// whole mV; a chip shows the same. Half of the sum, in mV.
    const ESP32S3_ROUNDING: [f64; 4] = [1.0, 1.0, 1.0, 1.5];

    // Test change TC-075-1 (docs/TEST_CHANGES.md): expected an ideal straight
    // line and no calibration values; emu#075 R2 asks for calibrated readings.
    #[test]
    fn esp32s3_calibrated_readings_are_the_engine_voltage() {
        // Each conversion another voltage, 2 to 98 % of the range.
        let asked = RefCell::new(Vec::new());
        let (_, text) = run(&ESP32S3, 1_300 * MS, 5 * MS, &|_| {
            let mut asked = asked.borrow_mut();
            // Two conversions before the first line.
            let line = asked.len().saturating_sub(2);
            let part = 0.02 + 0.96 * ((line / 8 * 7 + line % 8) % 24) as f64 / 23.0;
            asked.push(part * ESP32S3_RANGE[line % 4]);
            asked[asked.len() - 1]
        });
        let asked = asked.into_inner();
        let mut errors = [const { Vec::new() }; 8];
        let numbers = |line: &str| {
            let n: Result<Vec<usize>, _> = line.split(' ').map(str::parse).collect();
            n.ok().filter(|n| n.len() == 4)
        };
        // Test-Change TC-052-5: only complete lines. With the UART at its line
        // rate (emu#052) the run can end while a line is on the wire; its
        // cut digits are no reading.
        let complete = text.split_inclusive('\n').filter(|l| l.ends_with('\n'));
        for (i, n) in complete.map(str::trim_end).filter_map(numbers).enumerate() {
            let atten = n[1];
            assert_eq!((n[0], atten), (i % 8 / 4 + 1, i % 4), "{n:?}");
            let (want, lsb) = (asked[i + 2] * 1000.0, ESP32S3_RANGE[atten] / 4.096);
            let off = n[3] as f64 - want;
            assert!(
                off.abs() <= 2.0 * lsb + ESP32S3_ROUNDING[atten],
                "{n:?}: want {want} mV"
            );
            errors[i % 8].push(off);
        }
        // Without the rounding, on average: within 2 LSB.
        for (i, errors) in errors.iter().enumerate() {
            assert!(errors.len() >= 20, "{i}: {}", errors.len());
            let mean = errors.iter().sum::<f64>() / errors.len() as f64;
            let lsb = ESP32S3_RANGE[i % 4] / 4.096;
            assert!(mean.abs() <= 2.0 * lsb, "{i}: {mean} mV");
        }
    }

    #[test]
    fn esp32s3_calibrated_readings_stop_at_the_range() {
        // Negative: below ground and above the range the reading is the end
        // of the range, no voltage inside it.
        for (unit, atten, code, mv) in first_results(&ESP32S3, -0.3, 12.0) {
            let top = ESP32S3_RANGE[atten] * 1000.0;
            if unit == 1 {
                assert_eq!((code, mv), (0, 0), "attenuation {atten}");
            } else {
                assert_eq!(code, 4095, "attenuation {atten}");
                assert!((f64::from(mv) - top).abs() <= 2.0, "{mv} mV, want {top}");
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

    /// Answers conversions of the first pin until the session ends with an
    /// error: code and text, and the conversions before it.
    fn until_error(chip: &Chip, client: &mut Client) -> ((String, String), u32) {
        client.no_drain();
        let (mut until, mut converted) = (5 * MS, 0);
        client.send(&Message::Advance { until });
        loop {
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
                    return ((code, text), converted);
                }
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn channel_without_node_is_emu012() {
        // Negative: the ADC2 pin is not mapped as `adc`.
        for chip in [&ESP32, &ESP32S3] {
            let (child, mut client) = serve(chip, &chip.pins[..1]);
            let (error, converted) = until_error(chip, &mut client);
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

    // ------------------------------------------------- DMA (emu#075)

    /// Same chips with the two ADC1 pins of `examples/esp32-adc-dma`.
    const ESP32_DMA: Chip = Chip {
        pins: ["GPIO34", "GPIO35"],
        ..ESP32
    };
    const ESP32S3_DMA: Chip = Chip {
        pins: ["GPIO4", "GPIO5"],
        ..ESP32S3
    };

    /// Runs the DMA example to the end of its two rounds.
    fn run_dma(
        chip: &Chip,
        step: u64,
        volts: &dyn Fn(&str) -> f64,
    ) -> (Vec<(u64, String)>, String) {
        let served = serve_image(chip, "adc_dma", &[], &chip.pins);
        let (samples, text) = run_served(served, 250 * MS, step, volts);
        assert!(text.contains("stop 2\n"), "{}: {text}", chip.id);
        (samples, text)
    }

    /// Frame lines: results, then count, min, max of both channels, then
    /// which channel is first in memory (0 or 1).
    fn frames(text: &str) -> Vec<(i32, [[i32; 3]; 2], usize)> {
        let frame = |line: &str| {
            let part: Vec<&str> = line.split(' ').collect();
            let channel = |text: &str| {
                let n: Vec<i32> = text.split(':').map(|n| n.parse().unwrap()).collect();
                (n[0], [n[1], n[2], n[3]])
            };
            let (a, b) = (channel(part[1]), channel(part[2]));
            let first: i32 = part[3].parse().unwrap();
            assert!(first == a.0 || first == b.0, "{line}");
            let first = usize::from(first == b.0);
            (part[0].parse().unwrap(), [a.1, b.1], first)
        };
        let lines = text.lines().filter_map(|l| l.strip_prefix("frame "));
        lines.map(frame).collect()
    }

    #[test]
    fn dma_codes_and_rate_follow_the_engine() {
        for (one_shot, chip) in [(&ESP32, &ESP32_DMA), (&ESP32S3, &ESP32S3_DMA)] {
            let volts = |pin: &str| if pin == chip.pins[0] { 0.6 } else { 2.1 };
            let (samples, text) = run_dma(chip, 5 * MS, &volts);
            // The same voltages converted one by one on ADC1, 12 dB.
            let want = [0.6, 2.1].map(|v| first_results(one_shot, v, v)[3].2);
            let frames = frames(&text);
            assert_eq!(frames.len(), 16, "{}: {text}", chip.id);
            // I2S of the ESP32 swaps the two 16 bit results of a word.
            let first = usize::from(chip.id == "esp32");
            for frame in frames {
                let codes = want.map(|code| [50, code, code]);
                assert_eq!(frame, (100, codes, first), "{}", chip.id);
            }
            // 20 kHz within 1 %: in the firmware and between conversions.
            let rates = text.lines().filter_map(|l| l.strip_prefix("rate 700 "));
            let rates: Vec<f64> = rates.map(|us| us.parse().unwrap()).collect();
            assert_eq!(rates.len(), 2, "{}: {text}", chip.id);
            for us in rates {
                assert!((us / 35_000.0 - 1.0).abs() <= 0.01, "{}: {us} us", chip.id);
            }
            for (i, pair) in samples[..800].windows(2).enumerate() {
                let ps = (pair[1].0 - pair[0].0) as f64;
                assert!((ps / 50e6 - 1.0).abs() <= 0.01, "{}: {i} {ps}", chip.id);
                assert_ne!(pair[0].1, pair[1].1, "{}: {i}", chip.id);
            }
        }
    }

    #[test]
    fn dma_loses_and_repeats_no_result() {
        // Every conversion 2 mV more: each frame starts where the last ended.
        // Same conversions for other step sizes.
        for chip in [&ESP32_DMA, &ESP32S3_DMA] {
            let go = |step| {
                let next = RefCell::new(0.2);
                run_dma(chip, step, &|_| {
                    *next.borrow_mut() += 0.002;
                    let volts: f64 = *next.borrow();
                    0.2 + volts % 2.0
                })
            };
            let (samples, text) = go(5 * MS);
            // The first frames, before the voltage starts again at the bottom.
            let frames = frames(&text);
            for pair in frames[..8].windows(2) {
                for channel in 0..2 {
                    let (last, next) = (pair[0].1[channel], pair[1].1[channel]);
                    let gap = next[1] - last[2];
                    assert!((3..=7).contains(&gap), "{}: {pair:?}", chip.id);
                }
            }
            assert_eq!(go(1_300 * MS / 1000), (samples, text), "{}", chip.id);
        }
    }

    #[test]
    fn dma_channel_without_node_is_emu012() {
        // Negative: the second channel of the pattern is not mapped.
        for (chip, channel) in [(&ESP32_DMA, 7), (&ESP32S3_DMA, 4)] {
            let (child, mut client) = serve_image(chip, "adc_dma", &[], &chip.pins[..1]);
            let (error, converted) = until_error(chip, &mut client);
            let text = format!("EMU012: ADC channel {channel} has no mapped node");
            assert_eq!(error, ("P0014".into(), format!("endpoint error: {text}")));
            assert_eq!(converted, 1, "{}", chip.id);
            let (code, _, stderr) = finish(child);
            let warning = format!(
                "ADC1 channel {channel} is {}, not mapped with mode 'adc'",
                chip.pins[1]
            );
            assert_eq!(code, Some(1));
            assert_eq!(stderr, format!("warning EMU012: {warning}\nerror {text}\n"));
        }
    }

    // ------------------------------------------------ Wi-Fi (emu#075)

    #[test]
    fn esp32_adc2_is_taken_while_wifi_runs() {
        // Negative: between start and stop ADC2 gives ESP_ERR_TIMEOUT and
        // asks the engine nothing. Positive: ADC1 always, ADC2 again after.
        let dir = crate::temp_dir("esp32-adc-wifi");
        let radio = dir.join("cosim.toml");
        std::fs::write(
            &radio,
            "[[radio.node]]\nid = \"board\"\nposition = [1, 0, 1]\n",
        )
        .unwrap();
        let options = ["--radio", radio.to_str().unwrap()];
        let served = serve_image(&ESP32, "adc_wifi", &options, &ESP32.pins);
        let volts = |pin: &str| if pin == "GPIO34" { 0.6 } else { 1.2 };
        let (samples, text) = run_served(served, 1_000 * MS, 5 * MS, &volts);
        let want = [(0.6, 3), (1.2, 7)].map(|(v, i)| first_results(&ESP32, v, v)[i].2);
        let mut lines = text
            .lines()
            .skip_while(|line| !line.starts_with("before "))
            .filter(|line| {
                ["before ", "wifi ", "after ", "done"]
                    .iter()
                    .any(|s| line.starts_with(s))
            });
        for _ in 0..2 {
            for step in ["before", "wifi", "after"] {
                let adc1 = format!("{step} 1 ESP_OK {}", want[0]);
                assert_eq!(lines.next(), Some(adc1.as_str()), "{text}");
                let adc2 = if step == "wifi" {
                    "wifi 2 ESP_ERR_TIMEOUT -1".to_string()
                } else {
                    format!("{step} 2 ESP_OK {}", want[1])
                };
                assert_eq!(lines.next(), Some(adc2.as_str()), "{text}");
            }
        }
        assert_eq!(lines.next(), Some("done"), "{text}");
        let of = |pin: &str| samples.iter().filter(|s| s.1 == pin).count();
        assert_eq!((of("GPIO34"), of("GPIO4")), (6, 4));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
