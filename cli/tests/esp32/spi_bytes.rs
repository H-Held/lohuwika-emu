// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#098 on the `esp32` and `esp32s3` targets: 8 and 16 bit access to the
//! SPI2 (GPSPI2) registers. Module of `esp32.rs` (CI job `emulators`).
//! Firmware `examples/esp32-spi-bytes` (image `spi_bytes`): the driver sends
//! 0x0f, then the firmware writes a byte into `W0` and a half word into `W1`,
//! prints both registers and their parts, and sends one byte with byte
//! writes to `SPI_CMD`. Lines on UART0:
//! `bytes <W0> <byte +1> <byte +3> <W1> <half +0> <half +2>`,
//! `sent <W0>`.

mod speed_medium {
    use std::process::Child;

    use crate::client::Client;
    use crate::common::{finish, read_listening, spawn_in};
    use crate::matrix::spi_wire;
    use lohuwika_emu_bridge::protocol::{Encoding, Message};

    const MS: u64 = 1_000_000_000;

    struct Chip {
        id: &'static str,
        /// UART0 TX.
        tx: &'static str,
        sclk: &'static str,
        mosi: &'static str,
    }

    const ESP32: Chip = Chip {
        id: "esp32",
        tx: "GPIO1",
        sclk: "GPIO4",
        mosi: "GPIO26",
    };
    const ESP32S3: Chip = Chip {
        id: "esp32s3",
        tx: "GPIO43",
        sclk: "GPIO4",
        mosi: "GPIO38",
    };

    /// Edges (t, level) of one pin.
    type Edges = Vec<(u64, u8)>;

    fn serve(chip: &Chip) -> (Child, Client) {
        let firmware = format!("downloads/examples/{}/spi_bytes.bin", chip.id);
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
        client.hello_with(&["uart"]);
        let pins = [(chip.tx, "out"), (chip.sclk, "out"), (chip.mosi, "out")];
        client.pinmap_modes(chip.id, &pins);
        (child, client)
    }

    /// Runs until the last line of the firmware (`sent`, `timeout`, `err`)
    /// or 400 ms. Returns the UART0 lines and the edges (t, level) of SCLK
    /// and MOSI.
    fn session(chip: &Chip) -> (Vec<String>, Edges, Edges) {
        let (child, mut client) = serve(chip);
        let (mut text, mut sclk, mut mosi) = (Vec::new(), Vec::new(), Vec::new());
        // Only whole lines: UART bytes come in parts.
        let last = |text: &[u8]| {
            let text = String::from_utf8_lossy(text);
            let whole = text.rsplit_once('\n').map_or("", |(whole, _)| whole);
            whole
                .lines()
                .any(|l| l.starts_with("sent") || l.starts_with("timeout") || l.starts_with("err"))
        };
        while !last(&text) && client.accepted_time() < 400 * MS {
            let until = client.accepted_time() + 5 * MS;
            for message in client.advance(until).unwrap() {
                match message {
                    Message::Uart(uart) => text.extend(uart.data),
                    Message::Edge { t, pin, level } if pin == chip.sclk => sclk.push((t, level)),
                    Message::Edge { t, pin, level } if pin == chip.mosi => mosi.push((t, level)),
                    _ => {}
                }
            }
        }
        client.bye();
        let (code, _, stderr) = finish(child);
        assert_eq!(code, Some(0), "{}: {stderr}", chip.id);
        let lines = String::from_utf8_lossy(&text)
            .lines()
            .map(|l| l.trim_end_matches('\r').to_string())
            .filter(|l| {
                ["bytes", "sent", "timeout", "err"]
                    .iter()
                    .any(|w| l.starts_with(w))
            })
            .collect();
        (lines, sclk, mosi)
    }

    /// Bits of `byte`, MSB first.
    fn bits(byte: u8) -> Vec<u8> {
        (0..8).rev().map(|i| (byte >> i) & 1).collect()
    }

    fn sub_word(chip: &Chip) {
        let (lines, sclk, mosi) = session(chip);
        // C1 (R1, positive): the byte at W0 + 1 and the half word at W1 + 2
        // change only their bytes; reads of that size give their bytes.
        // Negative (C3): the QEMU before emu#098 stored the unshifted value
        // as the whole word ("bytes 000000a5 a5 a5 0000beef beef beef") and
        // read the low bytes at every offset.
        assert_eq!(
            lines,
            ["bytes 1122a544 a5 11 beef3344 3344 beef", "sent 1122a544"],
            "{}",
            chip.id
        );
        // C2 (R1, positive): the driver's 0x0f, then the LSB of W0 (0x44),
        // started by byte writes to SPI_CMD. Negative: 0xa5 (the byte
        // written) must not go out.
        let (wire, _) = match spi_wire(&sclk, &mosi) {
            Ok(wire) => wire,
            Err(e) => panic!("{}: {e}", chip.id),
        };
        let want: Vec<u8> = [bits(0x0f), bits(0x44)].concat();
        assert_eq!(wire, want, "{}: SCLK {sclk:?}", chip.id);
        assert_ne!(wire[8..], bits(0xa5), "{}", chip.id);
    }

    #[test]
    fn esp32_byte_and_half_word_writes_keep_the_other_bytes() {
        sub_word(&ESP32);
    }

    #[test]
    fn esp32s3_byte_and_half_word_writes_keep_the_other_bytes() {
        sub_word(&ESP32S3);
    }
}
