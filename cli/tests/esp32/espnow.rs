// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! ESP-NOW (emu#026) through `lohuwika-emu serve --radio`: the examples of
//! `examples/espnow-pair/`, the sender as the endpoint, receivers as
//! `[[radio.board]]`. Frames and loss: bridge/tests/espnow.rs. Module of
//! `esp32.rs`.

use super::common::{finish, spawn_in};
use super::temp_dir;

// ---------------------------------------------------------------- fast

#[test]
fn board_options_are_checked_before_qemu_starts() {
    let dir = temp_dir("esp32-board-options");
    let cases = [
        (
            "position = [1, 0, 0]\n",
            "error EMU064: radio config line 4: [[radio.board]] needs 'firmware'\n",
        ),
        (
            "firmware = \"x.bin\"\n",
            "error EMU064: radio config line 4: [[radio.board]] needs 'position'\n",
        ),
        (
            "firmware = \"x.bin\"\nposition = [1, 0, 0]\ntarget = \"stm32\"\n",
            "error EMU064: radio config line 7: target must be \"esp32\" or \"esp32s3\", not \
             \"stm32\"\n",
        ),
        (
            "firmware = \"x.bin\"\nposition = [1, 0, 0]\nmac = \"01:00:00:00:00:01\"\n",
            "error EMU064: radio config line 7: mac must be a unicast address \
             \"xx:xx:xx:xx:xx:xx\", not \"01:00:00:00:00:01\"\n",
        ),
        (
            "firmware = \"x.bin\"\nposition = [1, 0, 0]\nid = \"node\"\n",
            "error EMU060: duplicate radio node 'node'\n",
        ),
    ];
    let args = [
        "serve",
        "--target",
        "esp32s3",
        "--firmware",
        "x.bin",
        "--radio",
        "cosim.toml",
    ];
    for (keys, stderr) in cases {
        let text =
            format!("[[radio.node]]\nid = \"node\"\nposition = [0, 0, 0]\n[[radio.board]]\n{keys}");
        std::fs::write(dir.join("cosim.toml"), text).unwrap();
        let (code, _, text) = finish(spawn_in(&dir, &args));
        assert_eq!((code, text.as_str()), (Some(1), stderr));
    }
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
    /// Sender up (below 0.4 s) and 10 counters 100 ms apart.
    const END: u64 = 1_600 * MS;

    struct Run {
        /// Lines of the sender from the first "now:" on.
        sender: Vec<String>,
        /// Lines of each receiver from the first "now:" on.
        boards: Vec<Vec<String>>,
        stderr: String,
        code: Option<i32>,
    }

    fn lines(text: &str) -> Vec<String> {
        let from = text.find("now:").unwrap_or(text.len());
        let whole = text[from..].replace("\r\n", "\n");
        let end = whole.rfind('\n').map_or(0, |at| at + 1);
        whole[..end].lines().map(str::to_string).collect()
    }

    fn image(chip: &str, name: &str) -> String {
        let file = root().join(format!("downloads/examples/{chip}/{name}.bin"));
        file.to_str().unwrap().to_string()
    }

    /// The sender with receivers at these distances in m. `pin4` 0: to
    /// everyone. `firmware`, `extra`: image and more
    /// keys of every board.
    fn run(name: &str, chip: &str, places: &[f64], pin4: u8, firmware: &str, extra: &str) -> Run {
        let sender = image(chip, "espnow_sender");
        run_as(&sender, name, chip, places, pin4, firmware, extra)
    }

    fn run_as(
        sender: &str,
        name: &str,
        chip: &str,
        places: &[f64],
        pin4: u8,
        firmware: &str,
        extra: &str,
    ) -> Run {
        let dir = temp_dir(name);
        let mut config = "[[radio.node]]\nid = \"sender\"\nposition = [0, 0, 1]\n".to_string();
        for (k, x) in places.iter().enumerate() {
            config.push_str(&format!(
                "[[radio.board]]\nposition = [{x:.1}, 0, 1]\nfirmware = \"{firmware}\"\n\
                 log = \"{k}.log\"\n{extra}"
            ));
        }
        let radio = dir.join("cosim.toml");
        std::fs::write(&radio, config).unwrap();
        let args = [
            "serve",
            "--target",
            chip,
            "--firmware",
            sender,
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
        client.send(&Message::Edge {
            t: 0,
            pin: "GPIO4".to_string(),
            level: pin4,
        });
        let (mut now, mut uart, mut ended) = (0, String::new(), false);
        while now < END && !ended {
            match client.advance((now + 200 * MS).min(END)) {
                Ok(messages) => {
                    for message in messages {
                        match message {
                            Message::Stopped { at, .. } => now = at,
                            Message::Uart(bytes) => {
                                uart.push_str(&String::from_utf8_lossy(&bytes.data));
                            }
                            _ => {}
                        }
                    }
                }
                Err(_) => ended = true,
            }
        }
        if !ended {
            client.bye();
        }
        let (code, _, stderr) = finish(child);
        let boards = (0..places.len())
            .map(|k| std::fs::read(dir.join(format!("{k}.log"))).unwrap())
            .map(|log| lines(&String::from_utf8_lossy(&log)))
            .collect();
        std::fs::remove_dir_all(&dir).unwrap();
        Run {
            sender: lines(&uart),
            boards,
            stderr,
            code,
        }
    }

    /// The lines the sender prints before the first counter (C2, C5).
    const REFUSED: [&str; 2] = [
        "now: no peer ESP_ERR_ESPNOW_NOT_FOUND",
        "now: 251 bytes ESP_ERR_ESPNOW_ARG",
    ];

    fn pair(chip: &str) {
        let run = run(
            &format!("espnow-pair-{chip}"),
            chip,
            &[10.0],
            1,
            &image(chip, "espnow_receiver"),
            "",
        );
        assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
        // C2, C5, then C3.
        assert_eq!(run.sender[..2], REFUSED);
        let status = &run.sender[2..];
        assert!(status.len() >= 10, "{status:?}");
        assert!(status.iter().all(|line| line == "now: sent"), "{status:?}");
        // C1: every counter once, in order; 20 dBm less 60 dB at 10 m.
        let got = &run.boards[0];
        assert_eq!(got[0], "now: receiver 02:4d:53:01:00:04");
        let wanted: Vec<String> = (0..10).map(|k| format!("now: got {k} rssi -40")).collect();
        assert_eq!(got[1..11], wanted);
        assert!((status.len()..=status.len() + 1).contains(&(got.len() - 1)));
    }

    #[test]
    fn esp32s3_receiver_gets_the_counters_in_order() {
        pair("esp32s3");
    }

    #[test]
    fn esp32_receiver_gets_the_counters_in_order() {
        pair("esp32");
    }

    /// C4, C7.
    #[test]
    fn a_receiver_out_of_range_gets_nothing_and_the_sender_knows() {
        let run = run(
            "espnow-far",
            "esp32s3",
            &[100_000.0],
            1,
            &image("esp32s3", "espnow_receiver"),
            "",
        );
        assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
        assert_eq!(run.sender[..2], REFUSED);
        let status = &run.sender[2..];
        assert!(status.len() >= 10, "{status:?}");
        assert!(
            status.iter().all(|line| line == "now: failed"),
            "{status:?}"
        );
        assert_eq!(run.boards, [["now: receiver 02:4d:53:01:00:04"]]);
    }

    /// C6: broadcast to three boards, the last one out of range.
    #[test]
    fn broadcast_reaches_the_boards_in_range() {
        let run = run(
            "espnow-all",
            "esp32s3",
            &[10.0, 20.0, 100_000.0],
            0,
            &image("esp32s3", "espnow_receiver"),
            "",
        );
        assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
        assert!(run.sender[2..].iter().all(|line| line == "now: sent"));
        for (board, mac, rssi) in [(0, "04", -40), (1, "08", -46)] {
            let got = &run.boards[board];
            assert_eq!(got[0], format!("now: receiver 02:4d:53:01:00:{mac}"));
            let wanted: Vec<String> = (0..10)
                .map(|k| format!("now: got {k} for all rssi {rssi}"))
                .collect();
            assert_eq!(got[1..11], wanted);
        }
        assert_eq!(run.boards[2], ["now: receiver 02:4d:53:01:00:0c"]);
    }

    /// Keys, channel and peer list: only frames with the key of the receiver's
    /// peer entry arrive; the radio acknowledges the others too.
    #[test]
    fn only_frames_with_the_right_key_arrive() {
        let firmware = image("esp32s3", "espnow_keys");
        let run = run_as(
            &firmware,
            "espnow-keys",
            "esp32s3",
            &[10.0],
            1,
            &firmware,
            "",
        );
        assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
        let sender = [
            "now: channel 14 ESP_ERR_INVALID_ARG",
            "now: key for all ESP_ERR_ESPNOW_ARG",
            "now: 6 keys ESP_OK",
            "now: again ESP_ERR_ESPNOW_EXIST",
            "now: 7th key ESP_ERR_ESPNOW_FULL",
            "now: 20 peers ESP_OK",
            "now: 21st peer ESP_ERR_ESPNOW_FULL",
            "now: 20 peers, 6 keys",
            "now: deleted ESP_ERR_ESPNOW_NOT_FOUND",
            "now: channel 6",
            "now: sent",
            "now: sent",
            "now: sent",
            "now: channel 1 ESP_ERR_ESPNOW_CHAN",
            "now: sent",
            "now: done",
        ];
        assert_eq!(run.sender, sender);
        let got = [
            "now: channel 6",
            "now: got right key on channel 6",
            "now: got right again on channel 6",
        ];
        assert_eq!(run.boards, [got]);
    }

    /// Negative: the panic of a further board ends the run with its name.
    #[test]
    fn a_board_that_stops_is_emu073() {
        let run = run(
            "espnow-panic",
            "esp32s3",
            &[10.0],
            1,
            &image("esp32s3", "panic"),
            "",
        );
        assert_eq!(run.code, Some(1), "{}", run.stderr);
        assert_eq!(
            run.stderr,
            "error EMU073: radio board 'board1': EMU010 'downloads/esp32/qemu/bin/\
             qemu-system-xtensa' exited with code 0 during the run\n"
        );
    }

    /// `mac` and `target`: the board has the other chip and its own address.
    #[test]
    fn a_board_has_its_own_address_and_chip() {
        for (chip, other) in [("esp32", "esp32s3"), ("esp32s3", "esp32")] {
            let firmware = image(other, "espnow_receiver");
            let extra = format!("mac = \"24:0A:c4:00:00:10\"\ntarget = \"{other}\"\n");
            let name = format!("espnow-mac-{chip}");
            let run = run(&name, chip, &[10.0], 1, &firmware, &extra);
            assert_eq!((run.code, run.stderr.as_str()), (Some(0), ""));
            // The sender's peer address belongs to nobody now.
            assert!(run.sender[2..].iter().all(|line| line == "now: failed"));
            assert_eq!(run.boards, [["now: receiver 24:0a:c4:00:00:10"]]);
        }
    }
}
