// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#097 on the `esp32` target: edge cases of the I2C master model of
//! emu#088 (`qemu/patches/0027-esp32-i2c-pins.patch`). Module of `esp32.rs`
//! (CI job `emulators`). Firmware `examples/esp32/i2c_wire`: six phases of
//! I2C0 command lists, SCL on GPIO18, SDA on GPIO19; GPIO21 toggles before
//! phase 1 and after each phase (see its `main.c`). The pins report the
//! master's own drive (released: 1), so acknowledge bits and read data are
//! 1 unless the master drives them.

/// One symbol on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sym {
    Start,
    /// SDA at a rising SCL edge.
    Bit(u8),
    Stop,
}

/// Decodes the edges of SCL and SDA with times in `(from, to)`; the levels
/// before come from the edges before `from` (0 before the first edge).
/// Edges of both lines at the same time are refused: their order is not
/// defined.
pub fn decode(
    scl: &[(u64, u8)],
    sda: &[(u64, u8)],
    from: u64,
    to: u64,
) -> Result<Vec<Sym>, String> {
    let mut events: Vec<(u64, bool, u8)> = scl.iter().map(|&(t, l)| (t, true, l)).collect();
    events.extend(sda.iter().map(|&(t, l)| (t, false, l)));
    events.sort_by_key(|e| e.0);
    for pair in events.windows(2) {
        if pair[0].0 == pair[1].0 && pair[0].1 != pair[1].1 && pair[0].0 > from && pair[0].0 < to {
            return Err(format!(
                "SCL and SDA change at the same time {} ps",
                pair[0].0
            ));
        }
    }
    let (mut c, mut d) = (0u8, 0u8);
    let mut syms = Vec::new();
    // A rising SCL edge whose bit a start or stop condition may take back.
    let mut rise = false;
    for (t, is_scl, level) in events {
        if t >= to {
            break;
        }
        if t > from {
            if is_scl && c == 0 && level == 1 {
                syms.push(Sym::Bit(d));
                rise = true;
            } else if is_scl && level == 0 {
                rise = false;
            } else if !is_scl && c == 1 && d != level {
                if rise {
                    syms.pop();
                    rise = false;
                }
                syms.push(if level == 0 { Sym::Start } else { Sym::Stop });
            }
        }
        if is_scl {
            c = level;
        } else {
            d = level;
        }
    }
    Ok(syms)
}

/// The symbols of a byte, MSB first, and its acknowledge bit.
pub fn byte(value: u8, ack: u8) -> Vec<Sym> {
    let mut syms: Vec<Sym> = (0..8).rev().map(|i| Sym::Bit((value >> i) & 1)).collect();
    syms.push(Sym::Bit(ack));
    syms
}

/// A start, the bytes with their acknowledge bits, a stop.
fn frame(bytes: &[(u8, u8)]) -> Vec<Sym> {
    let mut syms = vec![Sym::Start];
    for &(value, ack) in bytes {
        syms.extend(byte(value, ack));
    }
    syms.push(Sym::Stop);
    syms
}

#[test]
fn the_decoder_finds_conditions_and_refuses_edges_at_the_same_time() {
    // emu#097, the decoder of these tests. Positive: start, one bit 1, stop.
    let scl = [(0, 1), (10, 0), (20, 1), (30, 0), (40, 1)];
    let sda = [(0, 1), (5, 0), (15, 1), (35, 0), (45, 1)];
    assert_eq!(
        decode(&scl, &sda, 1, 100),
        Ok(vec![Sym::Start, Sym::Bit(1), Sym::Stop])
    );
    // A repeated start takes back the bit of its rising SCL edge; then the
    // bits 0 and 1 without a stop.
    let scl = [(0, 1), (10, 0), (20, 1), (30, 0), (40, 1), (50, 0), (60, 1)];
    let sda = [(0, 1), (5, 0), (15, 1), (25, 0), (55, 1)];
    assert_eq!(
        decode(&scl, &sda, 1, 100),
        Ok(vec![Sym::Start, Sym::Start, Sym::Bit(0), Sym::Bit(1)])
    );
    // Negative: both lines rise at once (the bug of R3).
    let scl = [(0, 1), (10, 0), (20, 1)];
    let sda = [(0, 1), (5, 0), (20, 1)];
    assert_eq!(
        decode(&scl, &sda, 1, 100),
        Err("SCL and SDA change at the same time 20 ps".to_string())
    );
    // Negative: SCL rises with SDA high and nothing follows: no stop.
    let sda = [(0, 1), (5, 0), (15, 1)];
    assert_eq!(
        decode(&scl, &sda, 1, 100),
        Ok(vec![Sym::Start, Sym::Bit(1)])
    );
}

mod speed_medium {
    use std::sync::OnceLock;

    use super::{Sym, byte, decode, frame};
    use crate::client::Client;
    use crate::common::{finish, read_listening, spawn_in};
    use lohuwika_emu_bridge::protocol::{Encoding, Message};

    const MS: u64 = 1_000_000_000;
    /// One cycle of the 80 MHz APB clock in ps.
    const CYCLE: u64 = 12_500;
    const FIRMWARE: &str = "downloads/examples/esp32/i2c_wire.bin";

    struct Run {
        scl: Vec<(u64, u8)>,
        sda: Vec<(u64, u8)>,
        /// Times of the GPIO21 edges: before phase 1, after each phase.
        marks: Vec<u64>,
        text: String,
    }

    impl Run {
        /// The symbols of phase `n` (1 to 7).
        fn phase(&self, n: usize) -> Result<Vec<Sym>, String> {
            decode(&self.scl, &self.sda, self.marks[n - 1], self.marks[n])
        }

        /// Edges of `line` in phase `n`.
        fn edges(&self, line: &[(u64, u8)], n: usize) -> Vec<(u64, u8)> {
            let (from, to) = (self.marks[n - 1], self.marks[n]);
            line.iter()
                .copied()
                .filter(|&(t, _)| t > from && t < to)
                .collect()
        }
    }

    fn edges(events: &[Message], pin: &str) -> Vec<(u64, u8)> {
        events
            .iter()
            .filter_map(|message| match message {
                Message::Edge { t, pin: p, level } if p == pin => Some((*t, *level)),
                _ => None,
            })
            .collect()
    }

    /// `i2c_wire` until its last line, at most 300 ms, once for all tests.
    fn run() -> &'static Run {
        static RUN: OnceLock<Run> = OnceLock::new();
        RUN.get_or_init(|| {
            let mut child = spawn_in(
                &crate::root(),
                &[
                    "serve",
                    "--target",
                    "esp32",
                    "--firmware",
                    FIRMWARE,
                    "--encoding",
                    "json",
                ],
            );
            let Ok(spec) = read_listening(&mut child) else {
                let (code, _, stderr) = finish(child);
                panic!("serve did not start (exit {code:?}): {stderr}");
            };
            let mut client = Client::connect(&spec, Encoding::Json);
            // One stop per edge: no 100 ms wait after each (`classic.rs` has
            // that check for this target).
            client.no_drain();
            client.hello_with(&["uart"]);
            client.pinmap_modes(
                "esp32",
                &[
                    ("GPIO1", "out"),
                    ("GPIO18", "out"),
                    ("GPIO19", "out"),
                    ("GPIO21", "out"),
                ],
            );
            let mut events = Vec::new();
            let mut text = String::new();
            while client.accepted_time() < 300 * MS && !text.contains(" done\r\n") {
                let until = client.accepted_time() + 10 * MS;
                for message in client.advance(until).unwrap() {
                    if let Message::Uart(uart) = &message {
                        text.push_str(&String::from_utf8_lossy(&uart.data));
                    }
                    events.push(message);
                }
            }
            client.bye();
            let (code, _, stderr) = finish(child);
            assert_eq!(code, Some(0), "{stderr}");
            let marks: Vec<u64> = edges(&events, "GPIO21").iter().map(|e| e.0).collect();
            assert_eq!(marks.len(), 7, "GPIO21 edges {marks:?}, UART {text:?}");
            Run {
                scl: edges(&events, "GPIO18"),
                sda: edges(&events, "GPIO19"),
                marks,
                text,
            }
        })
    }

    /// The `i2c_wire` result line.
    fn result(run: &Run) -> &str {
        let start = run.text.find("i2c_wire ").unwrap_or(0);
        run.text[start..].trim_end()
    }

    #[test]
    fn a_write_after_an_address_nack_without_ack_check_reaches_no_device() {
        // R1 (C1). Address 0x10 (no device), then the data bytes 0x90 0x01
        // with ack check off. Positive: three bytes and a stop on the pins,
        // TRANS_COMPLETE (0x80) without ACK_ERR.
        let run = run();
        assert_eq!(run.phase(1), Ok(frame(&[(0x20, 1), (0x90, 1), (0x01, 1)])));
        // Negative (C2): the tmp105 at 0x48 got no transfer. Its register
        // pointer stays at the temperature: phase 4 reads its MSB 0x19
        // (25 degrees C). Before the fix 0x90 addressed it and 0x01 set the
        // pointer to the configuration register: read=0.
        assert_eq!(result(run), "i2c_wire a=80 b=400 read=19 done");
    }

    #[test]
    fn an_address_nack_with_ack_check_stops_after_the_address() {
        // R2 (C3), negative: the same write with ack check on ends with
        // ACK_ERR (0x400, no TRANS_COMPLETE) and a stop after the address.
        let run = run();
        assert_eq!(run.phase(2), Ok(frame(&[(0x20, 1)])));
        assert!(result(run).contains(" b=400 "), "{}", result(run));
    }

    #[test]
    fn a_command_without_line_change_after_end_keeps_the_levels() {
        // R3 (C4, C5). Phase 3: WRITE 0x90 (ACK), END, then WRITE with
        // BYTE_NUM 0 and STOP: SCL stays low until the stop condition. Before
        // the fix SCL rose at the WRITE with SDA high and no stop followed.
        let run = run();
        assert_eq!(run.phase(3), Ok(frame(&[(0x90, 1)])));
    }

    #[test]
    fn an_end_alone_after_a_read_with_ack_keeps_both_lines_low() {
        // R3 (C4, C5). Phase 4: READ with ACK (SDA low), END, END alone,
        // STOP. Before the fix both lines rose at once at the second END.
        let run = run();
        let mut expected = vec![Sym::Start];
        expected.extend(byte(0x91, 1));
        expected.extend(byte(0xff, 0));
        expected.push(Sym::Stop);
        assert_eq!(run.phase(4), Ok(expected));
        // The stop of phase 4: SCL rises, then SDA, one stop setup (400
        // cycles) later. Negative: no edge of SDA at the rise of SCL.
        let scl = run.edges(&run.scl, 4);
        let sda = run.edges(&run.sda, 4);
        let (scl_rise, sda_rise) = (scl[scl.len() - 1], sda[sda.len() - 1]);
        assert_eq!((scl_rise.1, sda_rise.1), (1, 1));
        assert_eq!(sda_rise.0 - scl_rise.0, 400 * CYCLE, "{scl:?} {sda:?}");
    }

    /// Phase `n` (5 or 6) at 20 kHz: (stop setup, time from the rise of SDA
    /// at the stop to the GPIO21 edge after TRANS_COMPLETE), in ps.
    fn stop_times(run: &Run, n: usize) -> (u64, u64) {
        assert_eq!(run.phase(n), Ok(frame(&[(0x20, 1)])), "phase {n}");
        let scl = run.edges(&run.scl, n);
        let sda = run.edges(&run.sda, n);
        let (scl_rise, sda_rise) = (scl[scl.len() - 1].0, sda[sda.len() - 1].0);
        // 20 kHz: SCL rises every 4000 cycles.
        let rises: Vec<u64> = scl.iter().filter(|e| e.1 == 1).map(|e| e.0).collect();
        assert_eq!(rises[1] - rises[0], 4000 * CYCLE, "phase {n}: {rises:?}");
        (sda_rise - scl_rise, run.marks[n] - sda_rise)
    }

    #[test]
    fn the_esp32_stop_hold_has_14_bits() {
        // R4 (C6, C7). The stop hold (I2C_SCL_STOP_HOLD_TIME, 14 bits on the
        // ESP32) is the time from the stop condition to TRANS_COMPLETE; the
        // firmware toggles GPIO21 when it sees TRANS_COMPLETE. Phase 5 has
        // 2000 cycles, phase 6 1000 cycles, the same code: the difference
        // is 1000 cycles (12.5 us) within 1 %. Before the fix 2000 was cut
        // to 2000 & 0x3ff = 976 cycles: the difference was -24 cycles.
        let run = run();
        let (setup5, hold5) = stop_times(run, 5);
        let (setup6, hold6) = stop_times(run, 6);
        let diff = hold5 as i64 - hold6 as i64;
        let expected = 1000 * CYCLE as i64;
        assert!(
            (diff - expected).abs() <= expected / 100,
            "stop hold 2000 and 1000 cycles: {hold5} ps and {hold6} ps, difference {diff} ps"
        );
        // Negative: the other ESP32 fields keep 10 bits. The firmware writes
        // I2C_SCL_STOP_SETUP 0x400 + 400: SDA rises 400 cycles after SCL,
        // not 1424.
        assert_eq!((setup5, setup6), (400 * CYCLE, 400 * CYCLE));
    }
}
