// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Wi-Fi (emu#025) through `lohuwika-emu serve --radio`: the example
//! `examples/esp32s3-wifi-http/` (esp_wifi shim of
//! `examples/components/esp_wifi/`) built for ESP32-S3 and ESP32 joins the
//! simulated access point, gets an address by DHCP and fetches a page from
//! a test server on the host. Module of `esp32.rs`, so the CI job
//! `emulators` runs its `speed_medium` tests.

use super::common::{finish, spawn_in};
use super::temp_dir;

// ---------------------------------------------------------------- fast

#[test]
fn radio_option_errors() {
    // R2: `--radio` reads the co-simulation file before QEMU starts.
    let dir = temp_dir("esp32-radio");
    std::fs::write(dir.join("bad.toml"), "[[radio.ap]]\nssid = \"x\"\n").unwrap();
    let cases = [
        (
            vec!["--radio", "bad.toml"],
            "error EMU064: radio config line 1: [[radio.ap]] needs 'channel'\n",
        ),
        (
            vec!["--radio-node", "board"],
            "error EMU072: '--radio-node' needs '--radio <file>'\n",
        ),
    ];
    for (options, stderr) in cases {
        let mut args = vec![
            "serve",
            "--target",
            "esp32s3",
            "--firmware",
            "wifi_http.bin",
        ];
        args.extend(options);
        let (code, _, text) = finish(spawn_in(&dir, &args));
        assert_eq!((code, text.as_str()), (Some(1), stderr));
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

// ---------------------------------------------------------------- medium

// QEMU and the examples build only on Linux here (scripts/build-qemu.sh).
#[cfg(target_os = "linux")]
mod speed_medium {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::process::Child;

    use super::super::client::Client;
    use super::super::root;
    use super::*;
    use lohuwika_emu_bridge::protocol::{Encoding, Message, Power};

    const MS: u64 = 1_000_000_000;
    const S: u64 = 1_000 * MS;
    /// Port of the page in the example (`http://192.168.4.1:18080/hello`).
    const PORT: u16 = 18080;
    const BODY: &str = "hello from the host";

    fn firmware(chip: &str) -> String {
        format!("downloads/examples/{chip}/wifi_http.bin")
    }

    /// Request lines seen by the test server.
    static REQUESTS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

    /// Starts once (tests run in parallel) a server on `PORT` that answers
    /// every connection with `BODY`.
    fn http_server() {
        static STARTED: std::sync::Once = std::sync::Once::new();
        STARTED.call_once(|| {
            let listener = TcpListener::bind(("127.0.0.1", PORT))
                .unwrap_or_else(|error| panic!("test needs port {PORT} free: {error}"));
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let Ok(mut stream) = stream else { return };
                    let mut request = Vec::new();
                    let mut buf = [0; 512];
                    while !request.windows(4).any(|w| w == b"\r\n\r\n") {
                        match stream.read(&mut buf) {
                            Ok(0) | Err(_) => break,
                            Ok(n) => request.extend(&buf[..n]),
                        }
                    }
                    let text = String::from_utf8_lossy(&request);
                    let line = text.lines().next().unwrap_or("").to_string();
                    REQUESTS.lock().unwrap().push(line);
                    let _ = write!(
                        stream,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{BODY}",
                        BODY.len()
                    );
                }
            });
        });
    }

    /// Co-simulation file: the example's, with `psk` and the access point
    /// at `distance` m (no wall).
    fn cosim(name: &str, psk: &str, distance: f64) -> PathBuf {
        let dir = temp_dir(name);
        let path = dir.join("cosim.toml");
        std::fs::write(
            &path,
            format!(
                "[[radio.node]]\nid = \"board\"\nposition = [{distance}, 0, 1]\n\
                 [[radio.ap]]\nssid = \"lohuwika-lab\"\npsk = \"{psk}\"\nchannel = 6\n\
                 position = [0, 0, 1]\nbridge = \"nat\"\n"
            ),
        )
        .unwrap();
        path
    }

    fn serve(chip: &str, radio: &str) -> (Child, Client) {
        serve_with(chip, &firmware(chip), &["--radio", radio], &["uart"])
    }

    fn serve_with(
        chip: &str,
        firmware: &str,
        options: &[&str],
        capabilities: &[&str],
    ) -> (Child, Client) {
        let mut args = vec!["serve", "--target", chip, "--firmware", firmware];
        args.extend(options);
        args.extend(["--encoding", "json"]);
        let mut child = spawn_in(&root(), &args);
        let Ok(spec) = super::super::common::read_listening(&mut child) else {
            let (code, _, stderr) = finish(child);
            panic!("serve did not start (exit {code:?}): {stderr}");
        };
        let mut client = Client::connect(&spec, Encoding::Json);
        client.hello_with(capabilities);
        let tx = if chip == "esp32" { "GPIO1" } else { "GPIO43" };
        client.pinmap_modes(chip, &[(tx, "out"), ("EN", "in")]);
        (child, client)
    }

    /// UART0 text from the first "wifi:" on, until `done` is in it and a
    /// line ends, or `end` ps; (text, time of the stop).
    fn run_until(client: &mut Client, done: &str, end: u64) -> (String, Option<u64>) {
        let mut t_acc = 0;
        let mut text = String::new();
        while t_acc < end {
            for message in client.advance((t_acc + 200 * MS).min(end)).unwrap() {
                match message {
                    Message::Stopped { at, .. } => t_acc = at,
                    Message::Uart(uart) => text.push_str(&String::from_utf8_lossy(&uart.data)),
                    _ => {}
                }
            }
            if text.contains(done) && text.ends_with("\r\n") {
                let from = text.find("wifi:").unwrap_or(0);
                return (text[from..].to_string(), Some(t_acc));
            }
        }
        let from = text.find("wifi:").unwrap_or(0);
        (text[from..].to_string(), None)
    }

    fn close(mut client: Client, child: Child) -> String {
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{stderr}");
        stderr
    }

    /// R4 for `chip`: join, DHCP, GET from the host, body on UART0.
    fn fetches_the_page(chip: &str) {
        http_server();
        let radio = root().join("examples/esp32s3-wifi-http/cosim.toml");
        let (child, mut client) = serve(chip, radio.to_str().unwrap());
        let (text, at) = run_until(&mut client, "http: done", 10 * S);
        close(client, child);
        assert!(at.is_some(), "no page within 10 s: {text:?}");
        assert_eq!(
            text,
            format!(
                "wifi: started\nwifi: got ip 192.168.4.100\nhttp: status 200 length {}\n\
                 {BODY}\nhttp: done\n",
                BODY.len()
            )
            .replace('\n', "\r\n")
        );
        assert!(
            REQUESTS
                .lock()
                .unwrap()
                .contains(&"GET /hello HTTP/1.1".to_string())
        );
    }

    #[test]
    fn esp32s3_fetches_the_page_through_the_access_point() {
        fetches_the_page("esp32s3");
    }

    #[test]
    fn esp32_fetches_the_page_through_the_access_point() {
        fetches_the_page("esp32");
    }

    /// `power` messages and UART0 text up to `done` or `end` ps.
    fn power_until(client: &mut Client, done: &str, end: u64) -> (Vec<Power>, String) {
        // Every WAITI stops the run.
        client.no_drain();
        let (mut t_acc, mut text, mut powers) = (0, String::new(), Vec::new());
        while t_acc < end && !text.contains(done) {
            for message in client.advance((t_acc + 200 * MS).min(end)).unwrap() {
                match message {
                    Message::Stopped { at, .. } => t_acc = at,
                    Message::Uart(uart) => text.push_str(&String::from_utf8_lossy(&uart.data)),
                    Message::Power(power) => powers.push(power),
                    _ => {}
                }
            }
        }
        (powers, text)
    }

    #[test]
    fn radio_states_come_as_power_messages() {
        // emu#064 R1, R2: `off` from reset to `esp_wifi_start`, then `rx`
        // and `tx` in turn while the example joins (no PSK match: it ends
        // early). The frames themselves: bridge/tests/wifi.rs.
        let radio = cosim("wifi-power", "another-psk", 5.0);
        let options = ["--radio", radio.to_str().unwrap()];
        let image = firmware("esp32s3");
        let (child, mut client) = serve_with("esp32s3", &image, &options, &["power", "uart"]);
        let (powers, text) = power_until(&mut client, "wifi: disconnected 15", 10 * S);
        close(client, child);
        assert!(text.contains("wifi: disconnected 15"), "{text:?}");
        assert!(
            powers.windows(2).all(|pair| pair[0].t <= pair[1].t),
            "time order"
        );
        // R4: the reset state of the CPU stays the first message.
        assert_eq!((powers[0].domain.as_str(), powers[0].t), ("cpu", 0));
        let states: Vec<_> = powers.iter().filter(|p| p.domain == "radio").collect();
        assert_eq!((states[0].state.as_str(), states[0].t), ("off", 0));
        assert_eq!(states[1].state, "rx");
        assert!(
            states[1].t > 10 * MS,
            "esp_wifi_start at {} ps",
            states[1].t
        );
        assert!(states.len() > 10, "{states:?}");
        for (n, power) in states.iter().enumerate().skip(1) {
            let want = if n % 2 == 1 { "rx" } else { "tx" };
            assert_eq!(power.state, want, "message {n}");
            assert_eq!((power.clock_hz, &power.detail), (None, &None));
        }
        for pair in states[1..].windows(2).filter(|pair| pair[0].state == "tx") {
            // Shortest: an ACK at 6 Mbit/s, 20 us + 14 x 8 / 6 us = 38.67 us
            // (airtime() in world.rs); longest: a management frame at 1 Mbit/s.
            let air = pair[1].t - pair[0].t;
            assert!((38_666_666..3_000_000_000).contains(&air), "{air} ps");
        }
        std::fs::remove_dir_all(radio.parent().unwrap()).unwrap();
    }

    /// Level of `EN` from now on.
    fn enable(client: &mut Client, level: u8) -> u64 {
        let t = client.accepted_time();
        let pin = "EN".to_string();
        client.send(&Message::Edge { t, pin, level });
        t
    }

    #[test]
    fn en_low_turns_the_radio_off_and_en_high_joins_again() {
        // emu#072 C1, C2, C4 with the firmware: `off` at the edge, then no
        // radio message for 500 ms; after EN high it gets its address again.
        let radio = cosim("wifi-en", "emulated-psk", 5.0);
        let options = ["--radio", radio.to_str().unwrap()];
        let image = firmware("esp32s3");
        let (child, mut client) = serve_with("esp32s3", &image, &options, &["power", "uart"]);
        let joined = "wifi: got ip 192.168.4.100";
        let (_, text) = power_until(&mut client, joined, 10 * S);
        assert!(text.contains(joined), "{text:?}");
        let off = enable(&mut client, 0);
        let mut states = Vec::new();
        while client.accepted_time() < off + 500 * MS {
            for message in client.advance(off + 500 * MS).unwrap() {
                match message {
                    Message::Power(p) if p.domain == "radio" => states.push((p.t, p.state)),
                    _ => {}
                }
            }
        }
        assert_eq!(states, [(off, "off".to_string())]);
        let on = enable(&mut client, 1);
        let (mut powers, mut text) = (Vec::new(), String::new());
        while client.accepted_time() < on + 10 * S && !text.contains(joined) {
            for message in client.advance(client.accepted_time() + 200 * MS).unwrap() {
                match message {
                    Message::Uart(uart) => text.push_str(&String::from_utf8_lossy(&uart.data)),
                    Message::Power(p) if p.domain == "radio" => powers.push(p),
                    _ => {}
                }
            }
        }
        close(client, child);
        assert!(text.contains(joined), "{text:?}");
        assert_eq!(powers[0].state, "rx");
        assert!(powers[0].t > on + 10 * MS, "{:?}", powers[0]);
        std::fs::remove_dir_all(radio.parent().unwrap()).unwrap();
    }

    // ------------------------------------------------ sleep (emu#073)

    /// UART0 lines of `examples/esp32s3-wifi-sleep` (without the ROM's).
    fn sleep_lines(text: &str) -> Vec<&str> {
        let ours = [
            "boot ", "wifi: ", "light ", "woke ", "linked ", "deep", "done", "timeout",
        ];
        text.lines()
            .map(|line| line.trim_end_matches('\r'))
            .filter(|line| ours.iter().any(|p| line.starts_with(p)))
            .collect()
    }

    /// The whole run of the example: two light sleeps, a deep sleep, the
    /// join after it.
    const SLEEP_RUN: [&str; 13] = [
        "boot 1",
        "wifi: got ip 192.168.4.100",
        "light 300",
        "woke 4",
        "linked 1",
        "light 7000",
        "woke 4",
        "wifi: disconnected 200",
        "wifi: got ip 192.168.4.100",
        "deep",
        "boot 2",
        "wifi: got ip 192.168.4.100",
        "done",
    ];

    /// `lines` with "woke 4" before "wifi: disconnected 200" after the 7 s
    /// sleep. Test-Change TC-094-2: two tasks print these two lines without
    /// synchronisation, about 0.1 ms apart, so either order is right
    /// (decisions/closed/2026-12-25-094-boot-times-and-wifi-line-order.md).
    /// Every other line keeps its place.
    fn in_run_order(mut lines: Vec<&str>) -> Vec<&str> {
        if lines.get(5..8) == Some(&["light 7000", "wifi: disconnected 200", "woke 4"]) {
            lines.swap(6, 7);
        }
        lines
    }

    #[test]
    fn only_the_two_lines_after_the_long_sleep_may_swap() {
        let swapped = |a: usize, b: usize| {
            let mut lines = SLEEP_RUN.to_vec();
            lines.swap(a, b);
            in_run_order(lines)
        };
        assert_eq!(in_run_order(SLEEP_RUN.to_vec()), SLEEP_RUN);
        assert_eq!(swapped(6, 7), SLEEP_RUN);
        // Negative: any other pair of different lines, a missing or a double line.
        for (a, first) in SLEEP_RUN.iter().enumerate() {
            for (b, second) in SLEEP_RUN.iter().enumerate().skip(a + 1) {
                if (a, b) != (6, 7) && first != second {
                    assert_ne!(swapped(a, b), SLEEP_RUN, "{a} {b}");
                }
            }
        }
        for (n, line) in SLEEP_RUN.iter().enumerate() {
            let mut lines = SLEEP_RUN.to_vec();
            lines.remove(n);
            assert_ne!(in_run_order(lines), SLEEP_RUN, "without {n}");
            let mut lines = SLEEP_RUN.to_vec();
            lines.insert(n, line);
            assert_ne!(in_run_order(lines), SLEEP_RUN, "double {n}");
        }
    }

    /// The example with `capabilities` until "done" or 40 s.
    fn sleep_run(name: &str, capabilities: &[&str]) -> (Vec<Power>, String) {
        let radio = cosim(name, "emulated-psk", 5.0);
        let options = ["--radio", radio.to_str().unwrap()];
        let image = "downloads/examples/esp32s3/wifi_sleep.bin";
        let (child, mut client) = serve_with("esp32s3", image, &options, capabilities);
        let (powers, text) = power_until(&mut client, "done", 40 * S);
        close(client, child);
        std::fs::remove_dir_all(radio.parent().unwrap()).unwrap();
        (powers, text)
    }

    /// Radio states in [from, to).
    fn radio_between(powers: &[Power], from: u64, to: u64) -> Vec<(u64, &str)> {
        powers
            .iter()
            .filter(|p| p.domain == "radio" && (from..to).contains(&p.t))
            .map(|p| (p.t, p.state.as_str()))
            .collect()
    }

    #[test]
    fn sleep_turns_the_radio_off_and_the_firmware_joins_again() {
        // emu#073 C1 to C4 with `power`. C1, C2: `off` at the deep sleep,
        // nothing until `esp_wifi_start` after the boot. C3: it joins again.
        // C4: each light sleep is `off` without any other radio state, `rx`
        // at the wake-up. The 7 s sleep ends the link (R2, reason 200).
        let (powers, text) = sleep_run("wifi-sleep", &["power", "uart"]);
        assert_eq!(in_run_order(sleep_lines(&text)), SLEEP_RUN, "{text:?}");
        let cpu: Vec<_> = powers.iter().filter(|p| p.domain == "cpu").collect();
        let ends = |state: &str| -> Vec<(u64, u64)> {
            cpu.iter()
                .enumerate()
                .filter(|(_, p)| p.state == state)
                .map(|(n, p)| (p.t, cpu.get(n + 1).map_or(u64::MAX, |next| next.t)))
                .collect()
        };
        let light = ends("light_sleep");
        assert_eq!(light.len(), 2, "{cpu:?}");
        for (from, to) in light {
            assert_eq!(radio_between(&powers, from, to), [(from, "off")]);
            assert_eq!(radio_between(&powers, to, to + 1), [(to, "rx")]);
        }
        let deep = ends("deep_sleep");
        assert_eq!(deep.len(), 1, "{cpu:?}");
        let (from, boot) = deep[0];
        assert_eq!(radio_between(&powers, from, boot), [(from, "off")]);
        let after = radio_between(&powers, boot, u64::MAX);
        assert_eq!(after[0].1, "rx");
        assert!(
            after[0].0 > boot + 10 * MS,
            "esp_wifi_start at {} ps",
            after[0].0
        );
    }

    #[test]
    fn sleep_turns_the_radio_off_also_without_power() {
        // emu#073 C5, R3: the engine does not agree `power`. The 7 s light
        // sleep still ends the link: the radio heard no beacon in it. Before
        // the fix the link stayed and "wifi: disconnected 200" was missing.
        let (powers, text) = sleep_run("wifi-sleep-plain", &["uart"]);
        assert_eq!(powers, []);
        assert_eq!(in_run_order(sleep_lines(&text)), SLEEP_RUN, "{text:?}");
    }

    #[test]
    fn without_radio_only_the_cpu_reports_power() {
        // Negative (emu#064 R3, eval C3): the same firmware without a Wi-Fi
        // device: `esp_wifi_init` fails, no `radio` message.
        let image = firmware("esp32s3");
        let (child, mut client) = serve_with("esp32s3", &image, &[], &["power", "uart"]);
        let (powers, text) = power_until(&mut client, "ESP_ERR_NOT_FOUND", 500 * MS);
        close(client, child);
        assert!(text.contains("ESP_ERR_NOT_FOUND"), "{text:?}");
        assert!(powers.len() > 3, "{powers:?}");
        assert!(powers.iter().all(|p| p.domain == "cpu"), "{powers:?}");
    }

    #[test]
    fn wrong_psk_is_reason_15_without_emulator_error() {
        let radio = cosim("wifi-psk", "another-psk", 5.0);
        let (child, mut client) = serve("esp32s3", radio.to_str().unwrap());
        let (text, at) = run_until(&mut client, "wifi: disconnected", 10 * S);
        let stderr = close(client, child);
        assert!(at.is_some(), "{text:?}");
        assert_eq!(text, "wifi: started\r\nwifi: disconnected 15\r\n");
        assert_eq!(stderr, "");
        std::fs::remove_dir_all(radio.parent().unwrap()).unwrap();
    }

    #[test]
    fn out_of_range_is_reason_201() {
        let radio = cosim("wifi-far", "emulated-psk", 5000.0);
        let (child, mut client) = serve("esp32s3", radio.to_str().unwrap());
        let (text, at) = run_until(&mut client, "wifi: disconnected", 10 * S);
        close(client, child);
        assert!(at.is_some(), "{text:?}");
        assert_eq!(text, "wifi: started\r\nwifi: disconnected 201\r\n");
        std::fs::remove_dir_all(radio.parent().unwrap()).unwrap();
    }
}
