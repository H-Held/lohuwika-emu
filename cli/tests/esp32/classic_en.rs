// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#048 on the `esp32` target: chip enable `EN` and strapping pins, as
//! `upload.rs` for the ESP32-S3. ROM banner on UART0 (GPIO1) after each
//! start: `rst:0x1 (POWERON_RESET),boot:0x13 (SPI_FAST_FLASH_BOOT)`; the
//! boot number is `GPIO_STRAP`: bit 4 GPIO0, 3 GPIO2, 2 GPIO4, 1 GPIO15,
//! 0 GPIO5 (ESP32 TRM).

mod speed_medium {
    use std::process::Child;

    use crate::client::Client;
    use crate::common::{finish, read_listening, spawn_in};
    use lohuwika_emu_bridge::protocol::{Encoding, Message};

    const US: u64 = 1_000_000;
    const MS: u64 = 1_000_000_000;
    const CHUNK: u64 = 20 * MS;
    const FLASH_BOOT: &str = "rst:0x1 (POWERON_RESET),boot:0x13 (SPI_FAST_FLASH_BOOT)";
    const DOWNLOAD: &str = "boot:0x3 (DOWNLOAD_BOOT(UART0/UART1/SDIO_REI_REO_V2))\r\n\
                            waiting for download";

    fn serve() -> (Child, Client) {
        let mut child = spawn_in(
            &crate::root(),
            &[
                "serve",
                "--target",
                "esp32",
                "--firmware",
                "downloads/examples/esp32/blink.bin",
                "--encoding",
                "json",
            ],
        );
        let Ok(spec) = read_listening(&mut child) else {
            let (code, _, stderr) = finish(child);
            panic!("serve did not start (exit {code:?}): {stderr}");
        };
        let mut client = Client::connect(&spec, Encoding::Json);
        // One stop per UART byte: no 100 ms wait after each (`classic.rs` has
        // that check for this target).
        client.no_drain();
        client.hello_with(&["uart"]);
        client.pinmap_modes(
            "esp32",
            &[
                ("GPIO2", "out"),
                ("GPIO1", "out"),
                ("EN", "in"),
                ("GPIO0", "in"),
                ("GPIO4", "in"),
                ("GPIO12", "in"),
                ("GPIO15", "in"),
            ],
        );
        (child, client)
    }

    fn close(mut client: Client, child: Child) {
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{stderr}");
    }

    fn input(client: &mut Client, t: u64, pin: &str, level: u8) {
        client.send(&Message::Edge {
            t,
            pin: pin.to_string(),
            level,
        });
    }

    /// Output events up to `end` in horizons of at most `step`.
    fn run(client: &mut Client, end: u64, step: u64, events: &mut Vec<Message>) {
        while client.accepted_time() < end {
            let until = (client.accepted_time() + step).min(end);
            for message in client.advance(until).unwrap() {
                if !matches!(message, Message::Stopped { .. }) {
                    events.push(message);
                }
            }
        }
    }

    /// UART0 text sent in `[from, to)`.
    fn text(events: &[Message], from: u64, to: u64) -> String {
        let bytes: Vec<u8> = events
            .iter()
            .filter_map(|message| match message {
                Message::Uart(uart) if uart.t >= from && uart.t < to => Some(uart.data.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    fn gpio2(events: &[Message]) -> Vec<(u64, u8)> {
        events
            .iter()
            .filter_map(|message| match message {
                Message::Edge { t, pin, level } if pin == "GPIO2" => Some((*t, *level)),
                _ => None,
            })
            .collect()
    }

    /// `blink` to 50 ms, EN low with the levels `straps` at 50 ms, EN high
    /// at 60 ms, run to `end`, horizons of at most `step`.
    fn en_pulse(straps: &[(&str, u8)], end: u64, step: u64) -> Vec<Message> {
        let (child, mut client) = serve();
        let mut events = Vec::new();
        run(&mut client, 50 * MS, step, &mut events);
        input(&mut client, 50 * MS, "EN", 0);
        for (pin, level) in straps {
            input(&mut client, 50 * MS, pin, *level);
        }
        run(&mut client, 60 * MS, step, &mut events);
        input(&mut client, 60 * MS, "EN", 1);
        run(&mut client, end, step, &mut events);
        close(client, child);
        events
    }

    #[test]
    fn gpio0_low_at_en_rise_enters_download_mode() {
        let events = en_pulse(&[("GPIO0", 0)], 100 * MS, CHUNK);
        assert!(text(&events, 0, 50 * MS).contains(FLASH_BOOT));
        // Chip off: GPIO2 reported low at most once, no output.
        let edges = gpio2(&events);
        assert!(edges.iter().any(|(t, _)| *t < 50 * MS), "{edges:?}");
        let off: Vec<_> = edges.iter().filter(|(t, _)| *t >= 50 * MS).collect();
        assert!(off.is_empty() || off == [&(50 * MS, 0)], "{off:?}");
        assert_eq!(text(&events, 50 * MS, 60 * MS), "");
        let after = text(&events, 60 * MS, 100 * MS);
        assert!(after.contains(DOWNLOAD), "{after:?}");
        assert!(!after.contains("FLASH_BOOT"), "{after:?}");
        // The reset runs at the EN edge, not at the end of a horizon.
        assert_eq!(en_pulse(&[("GPIO0", 0)], 100 * MS, 1_300 * US), events);
    }

    #[test]
    fn en_pulse_boots_the_flash_again() {
        // The second start is the first one, 60 ms later.
        let events = en_pulse(&[], 110 * MS, CHUNK);
        let first = text(&events, 0, 50 * MS);
        assert!(first.contains(FLASH_BOOT), "{first:?}");
        assert_eq!(text(&events, 60 * MS, 110 * MS), first);
        let edges = gpio2(&events);
        let early: Vec<_> = edges.iter().filter(|(t, _)| *t < 50 * MS).collect();
        let late: Vec<_> = edges.iter().filter(|(t, _)| *t > 60 * MS).collect();
        assert!(early.len() >= 5, "{early:?}");
        assert!(early.len().abs_diff(late.len()) <= 1, "{early:?} {late:?}");
        for (a, b) in early.iter().zip(&late) {
            assert_eq!(a.1, b.1);
            assert!((a.0 + 60 * MS).abs_diff(b.0) <= 100 * US, "{a:?} {b:?}");
        }
    }

    #[test]
    fn strapping_inputs_at_time_zero_set_the_boot_number() {
        // GPIO4 high (bit 2): still a flash boot, other GPIO_STRAP.
        let (child, mut client) = serve();
        input(&mut client, 0, "GPIO4", 1);
        let mut events = Vec::new();
        run(&mut client, 20 * MS, CHUNK, &mut events);
        close(client, child);
        let banner = text(&events, 0, 20 * MS);
        assert!(
            banner.contains("boot:0x17 (SPI_FAST_FLASH_BOOT)"),
            "{banner:?}"
        );
    }

    #[test]
    fn gpio15_low_silences_the_rom_log() {
        // MTDO low: the ROM prints nothing, the firmware starts as usual.
        let (child, mut client) = serve();
        input(&mut client, 0, "GPIO15", 0);
        let mut events = Vec::new();
        run(&mut client, 50 * MS, CHUNK, &mut events);
        close(client, child);
        assert_eq!(text(&events, 0, 50 * MS), "");
        assert!(gpio2(&events).len() >= 5, "{events:?}");
    }

    #[test]
    fn en_low_at_time_zero_holds_the_chip_until_it_rises() {
        let (child, mut client) = serve();
        input(&mut client, 0, "EN", 0);
        let mut events = Vec::new();
        run(&mut client, 10 * MS, CHUNK, &mut events);
        assert!(events.is_empty(), "{events:?}");
        input(&mut client, 10 * MS, "EN", 1);
        run(&mut client, 60 * MS, CHUNK, &mut events);
        close(client, child);
        let banner = text(&events, 10 * MS, 60 * MS);
        assert!(banner.starts_with("ets "), "{banner:?}");
        assert!(banner.contains(FLASH_BOOT), "{banner:?}");
        assert!(!gpio2(&events).is_empty());
    }

    #[test]
    fn gpio12_high_at_en_rise_is_emu050() {
        // Negative: flash supply 1.8 V. High while running is allowed.
        let reason = "invalid strapping at EN rise: GPIO12=1 sets the flash supply to 1.8 V, \
                      the flash needs 3.3 V";
        let (child, mut client) = serve();
        let mut events = Vec::new();
        run(&mut client, 10 * MS, CHUNK, &mut events);
        input(&mut client, 10 * MS, "GPIO12", 1);
        run(&mut client, 20 * MS, CHUNK, &mut events);
        input(&mut client, 20 * MS, "EN", 0);
        run(&mut client, 30 * MS, CHUNK, &mut events);
        input(&mut client, 30 * MS, "EN", 1);
        client.send(&Message::Advance { until: 40 * MS });
        assert_eq!(client.expect_endpoint_error(), format!("EMU050: {reason}"));
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(1), "{stderr}");
        assert!(
            stderr.ends_with(&format!("error EMU050: {reason}\n")),
            "{stderr}"
        );
    }
}
