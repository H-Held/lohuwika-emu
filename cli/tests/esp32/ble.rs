// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Bluetooth LE (emu#027) through `lohuwika-emu serve --radio`: the NimBLE
//! example `examples/esp32s3-ble-sensor/` (HCI transport of
//! `examples/components/lohuwika_ble/`) on ESP32-S3 and ESP32 with a simulated
//! phone. Link layer, host and script: bridge/tests/ble.rs. Module of
//! `esp32.rs`.

use super::common::{finish, spawn_in};
use super::temp_dir;

// ---------------------------------------------------------------- fast

#[test]
fn phone_options_are_checked_before_qemu_starts() {
    let dir = temp_dir("esp32-ble-options");
    let phone = |keys: &str| {
        format!(
            "[[radio.node]]\nid = \"board\"\nposition = [0, 0, 0]\n[[radio.ble_central]]\n{keys}"
        )
    };
    std::fs::write(dir.join("bad.jsonl"), "# a\n{\"op\":\"fly\"}\n").unwrap();
    std::fs::write(dir.join("good.jsonl"), "").unwrap();
    let cases = [
        (
            phone("position = [1, 0, 0]\n"),
            "error EMU064: radio config line 4: [[radio.ble_central]] needs 'script'\n",
        ),
        (
            phone("position = [1, 0, 0]\nscript = \"bad.jsonl\"\n"),
            "error EMU081: ble script 'bad.jsonl' line 2: unknown op 'fly'\n",
        ),
        (
            phone("position = [1, 0, 0]\nscript = \"good.jsonl\"\nid = \"board\"\n"),
            "error EMU060: duplicate radio node 'board'\n",
        ),
        (
            phone("position = [1, 0, 0]\nscript = \"good.jsonl\"\ncolour = \"red\"\n"),
            "error EMU064: radio config line 7: unknown key 'colour' in [[radio.ble_central]]\n",
        ),
    ];
    let args = [
        "serve",
        "--target",
        "esp32s3",
        "--firmware",
        "ble_sensor.bin",
        "--radio",
        "cosim.toml",
    ];
    for (text, stderr) in cases {
        std::fs::write(dir.join("cosim.toml"), text).unwrap();
        let (code, _, text) = finish(spawn_in(&dir, &args));
        assert_eq!((code, text.as_str()), (Some(1), stderr));
    }
    // The system's reason for a missing file differs per platform.
    let text = phone("position = [1, 0, 0]\nscript = \"none.jsonl\"\n");
    std::fs::write(dir.join("cosim.toml"), text).unwrap();
    let (code, _, text) = finish(spawn_in(&dir, &args));
    assert_eq!(code, Some(1));
    assert!(
        text.starts_with("error EMU081: cannot read ble script 'none.jsonl': "),
        "{text}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---------------------------------------------------------------- medium

// QEMU and the examples build only on Linux here (scripts/build-qemu.sh).
#[cfg(target_os = "linux")]
mod speed_medium {
    use super::super::client::Client;
    use super::super::root;
    use super::*;
    use lohuwika_emu_bridge::protocol::{Encoding, Message};

    const MS: u64 = 1_000_000_000;
    const S: u64 = 1_000 * MS;
    const UNSUPPORTED: &str = "warning EMU083: ble HCI command 0x2031 of 'board' not supported, \
                               answered with 'unknown command'\n";

    struct Run {
        /// UART0 from the first "ble:" on.
        uart: String,
        stderr: String,
        /// Phone log.
        log: Vec<String>,
    }

    /// Runs the example with the phone script `script`, `extra` config and
    /// GPIO4 at `pin4` until the firmware printed `done` or to `end` ps.
    fn run(
        name: &str,
        chip: &str,
        script: &str,
        extra: &str,
        pin4: u8,
        done: &str,
        end: u64,
    ) -> Run {
        let dir = temp_dir(name);
        std::fs::write(dir.join("phone.jsonl"), script).unwrap();
        let config = format!(
            "[[radio.node]]\nid = \"board\"\nposition = [0, 0, 1]\ntx_power_dbm = 9\n\
             [[radio.ble_central]]\nid = \"phone\"\nposition = [3, 0, 1]\n\
             script = \"phone.jsonl\"\nlog = \"phone.log\"\n{extra}"
        );
        let radio = dir.join("cosim.toml");
        std::fs::write(&radio, config).unwrap();
        let firmware = format!("downloads/examples/{chip}/ble_sensor.bin");
        let args = [
            "serve",
            "--target",
            chip,
            "--firmware",
            &firmware,
            "--radio",
            radio.to_str().unwrap(),
            "--encoding",
            "json",
        ];
        let mut child = spawn_in(&root(), &args);
        let Ok(spec) = super::super::common::read_listening(&mut child) else {
            let (code, _, stderr) = finish(child);
            panic!("serve did not start (exit {code:?}): {stderr}");
        };
        let mut client = Client::connect(&spec, Encoding::Json);
        client.hello_with(&["uart"]);
        // Every UART byte stops the run.
        client.no_drain();
        let tx = if chip == "esp32" { "GPIO1" } else { "GPIO43" };
        client.pinmap_modes(chip, &[(tx, "out"), ("GPIO4", "in")]);
        let pin = "GPIO4".to_string();
        client.send(&Message::Edge {
            t: 0,
            pin,
            level: pin4,
        });
        let (mut now, mut uart) = (0, String::new());
        while now < end && !(uart.contains(done) && uart.ends_with('\n')) {
            for message in client.advance((now + 200 * MS).min(end)).unwrap() {
                match message {
                    Message::Stopped { at, .. } => now = at,
                    Message::Uart(bytes) => uart.push_str(&String::from_utf8_lossy(&bytes.data)),
                    _ => {}
                }
            }
        }
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{stderr}");
        let log = std::fs::read_to_string(dir.join("phone.log")).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let from = uart.find("ble:").unwrap_or(0);
        Run {
            uart: uart[from..].replace("\r\n", "\n"),
            stderr,
            log: log.lines().map(str::to_string).collect(),
        }
    }

    fn of<'a>(log: &'a [String], event: &str) -> Vec<&'a str> {
        let key = format!("\"event\":\"{event}\"");
        log.iter()
            .map(String::as_str)
            .filter(|line| line.contains(&key))
            .collect()
    }

    fn field<'a>(line: &'a str, key: &str) -> &'a str {
        let key = format!("\"{key}\":");
        let rest = &line[line.find(&key).unwrap() + key.len()..];
        rest.split([',', '}']).next().unwrap().trim_matches('"')
    }

    fn example() -> String {
        std::fs::read_to_string(root().join("examples/esp32s3-ble-sensor/phone.jsonl")).unwrap()
    }

    /// C1, C3, C5, C7 with the script of the example.
    fn phone_talks_to_the_sensor(chip: &str) {
        let name = format!("ble-example-{chip}");
        let done = "reason 0x13\r\nble: advertising rc 0";
        let run = run(&name, chip, &example(), "", 1, done, 15 * S);
        assert_eq!(
            run.uart,
            "ble: init ESP_OK\nble: phy rc 0x201\nble: advertising rc 0\n\
             ble: connected status 0\nble: written 2a\nble: disconnected reason 0x13\n\
             ble: advertising rc 0\n",
            "{:#?}",
            run.log
        );
        // NimBLE on the ESP32 also asks for HCI flow control; it runs without.
        let flow = UNSUPPORTED.replace("0x2031", "0x0c31");
        let flow = if chip == "esp32" { &flow } else { "" };
        assert_eq!(run.stderr, format!("{flow}{UNSUPPORTED}"));
        assert_eq!(field(of(&run.log, "found")[0], "name"), "sensor");
        assert_eq!(field(of(&run.log, "read")[0], "value"), "57");
        let values: Vec<u8> = of(&run.log, "notify")
            .iter()
            .map(|line| u8::from_str_radix(field(line, "value"), 16).unwrap())
            .collect();
        assert!(values.len() >= 10, "{values:?}");
        assert!(values.windows(2).all(|w| w[0] < w[1]), "{values:?}");
        assert_eq!(of(&run.log, "done").len(), 1);
    }

    #[test]
    fn esp32s3_sensor_sends_ten_notifications_to_the_phone() {
        phone_talks_to_the_sensor("esp32s3");
    }

    #[test]
    fn esp32_sensor_sends_ten_notifications_to_the_phone() {
        phone_talks_to_the_sensor("esp32");
    }

    /// C2 and C8: the script ends with `EMU080`, the firmware runs on.
    #[test]
    fn a_device_that_does_not_advertise_is_emu080() {
        for (name, wanted, pin4, last) in [
            ("ble-nope", "nope", 1, "ble: advertising rc 0\n"),
            ("ble-quiet", "sensor", 0, "ble: quiet\n"),
        ] {
            let script = format!("{{\"op\":\"connect\",\"name\":\"{wanted}\",\"timeout_s\":10}}\n");
            let run = run(name, "esp32s3", &script, "", pin4, "\0", 10 * S + 100 * MS);
            let text = format!("ble device '{wanted}' not found within 10 s");
            assert_eq!(run.stderr, format!("{UNSUPPORTED}warning EMU080: {text}\n"));
            assert!(run.uart.ends_with(last), "{:?}", run.uart);
            assert_eq!(run.log.len(), 1);
            assert_eq!(field(&run.log[0], "t"), (10 * S).to_string());
            assert_eq!(field(&run.log[0], "code"), "EMU080");
            assert_eq!(field(&run.log[0], "text"), text);
        }
    }

    /// Negative: no `--radio`, no controller. The firmware runs on, NimBLE
    /// never gets ready.
    #[test]
    fn without_radio_the_host_stack_never_gets_ready() {
        let args = [
            "serve",
            "--target",
            "esp32s3",
            "--firmware",
            "downloads/examples/esp32s3/ble_sensor.bin",
            "--encoding",
            "json",
        ];
        let mut child = spawn_in(&root(), &args);
        let spec = super::super::common::read_listening(&mut child).unwrap();
        let mut client = Client::connect(&spec, Encoding::Json);
        client.hello_with(&["uart"]);
        client.no_drain();
        client.pinmap_modes("esp32s3", &[("GPIO43", "out")]);
        let (mut now, mut uart) = (0, String::new());
        while now < 3 * S {
            for message in client.advance((now + 200 * MS).min(3 * S)).unwrap() {
                match message {
                    Message::Stopped { at, .. } => now = at,
                    Message::Uart(bytes) => uart.push_str(&String::from_utf8_lossy(&bytes.data)),
                    _ => {}
                }
            }
        }
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{stderr}");
        let from = uart.find("ble:").unwrap();
        assert_eq!(&uart[from..], "ble: init ESP_OK\r\n");
    }

    /// C4: reason 0x08 (Connection Timeout) in the firmware.
    #[test]
    fn a_phone_out_of_range_is_a_supervision_timeout() {
        let script = "{\"op\":\"connect\",\"name\":\"sensor\"}\n\
                      {\"op\":\"move\",\"position\":[5000,0,1]}\n\
                      {\"op\":\"wait_disconnect\"}\n";
        let done = "ble: disconnected";
        let run = run("ble-range", "esp32s3", script, "", 1, done, 15 * S);
        assert!(
            run.uart
                .contains("ble: connected status 0\nble: disconnected reason 0x08\n"),
            "{:?}",
            run.uart
        );
        assert_eq!(field(of(&run.log, "disconnected")[0], "reason"), "8");
    }

    /// C6.
    #[test]
    fn a_wall_of_10_db_lowers_the_rssi_by_10_db() {
        let wall = "[[radio.wall]]\nfrom = [1.5, -5]\nto = [1.5, 5]\nloss_db = 10\n".to_string();
        let script = "{\"op\":\"connect\",\"name\":\"sensor\"}\n";
        let mut levels = Vec::new();
        for (name, extra) in [("ble-open", String::new()), ("ble-wall", wall)] {
            let done = "ble: connected";
            let run = run(name, "esp32s3", script, &extra, 1, done, 5 * S);
            let found = of(&run.log, "found");
            levels.push(field(found[0], "rssi").parse::<i32>().unwrap());
        }
        assert!((8..=12).contains(&(levels[0] - levels[1])), "{levels:?}");
    }
}
