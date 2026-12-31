// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Targets `esp32s3` (emu#006) and `esp32` (emu#021): the Espressif QEMU
//! fork with the lohuwika-emu bridge (`qemu/hooks/`, `qemu/patches/`, built
//! by `scripts/build-qemu.sh`) runs as a child process. The bridge object
//! `lohuwika-emu` speaks the line protocol of [`crate::line_child`] on
//! stdin/stdout, times in ps. [`Chip`] holds what differs per chip.
//!
//! Time: `-icount shift=2,sleep=off,align=off`. Every instruction takes
//! 4 ns of virtual time and the clock does not depend on the host, so two
//! runs give the same events. Idle time (WAITI) jumps to the next timer.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::ble::script::{self, Step};
use crate::child::require_files;
use crate::hex::{hex, unhex};
use crate::line_child::{LineChild, Wire, frame_bits};
use crate::mem::{RunReport, Watch};
use crate::module::{Module, PsramMode};
use crate::radio::{AccessPoint, BleCentral, Board, Node, RadioConfig, RadioError};
use crate::wifi::World;
use crate::{Adapter, Error, Level, PinCaps, PowerEvent, SimTime, Stop, UartEvent};

/// QEMU built by `scripts/build-qemu.sh`, relative to the repository root.
#[cfg(not(windows))]
pub const PROGRAM: &str = "downloads/esp32/qemu/bin/qemu-system-xtensa";
/// QEMU of the Windows package (`scripts/build-qemu-windows.sh`, emu#018 R1).
#[cfg(windows)]
pub const PROGRAM: &str = "downloads/esp32/qemu/bin/qemu-system-xtensa.exe";
/// Null device for QEMU's log file (`-D`): `/dev/null` does not exist on Windows.
const NULL_DEVICE: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };
/// ESP32 ROM images (PRO and APP core) of `scripts/fetch-esp32-rom.sh`
/// (emu#021 R4) in the development layout.
const ESP32_ROM_DIR: &str = "downloads/esp32/rom";
const BIOS_DIR: &str = "downloads/esp32/qemu/share/qemu";
/// Virtual ns per instruction: 2^ICOUNT_SHIFT.
const ICOUNT_SHIFT: u32 = 2;
/// Longest common step with further boards (emu#026). An ESP-NOW frame is on
/// the air for at least 536 us, so none reaches a firmware late.
const BOARD_STEP_PS: u64 = 500_000_000;

/// What differs between the QEMU targets.
#[derive(Debug)]
pub struct Chip {
    /// Target id and QEMU machine (`-M`).
    pub id: &'static str,
    /// Name in messages.
    pub name: &'static str,
    /// Chip ID in the extended header of the bootloader image (offset 12).
    chip_id: u16,
    /// Flash offset of the bootloader image.
    boot_offset: u64,
    pins: &'static [&'static str],
    /// Default UART pins of ESP-IDF: (TX, RX) per UART.
    uart_pins: &'static [(&'static str, &'static str)],
    /// The GPIO model reports the UART pins of the GPIO matrix (emu#040):
    /// TX bytes carry their pins, RX bytes go by pin (`rx` line).
    uart_routing: bool,
    /// Pins without an output driver.
    input_only: &'static [&'static str],
    /// GPIOs with a channel of ADC1 or ADC2 (emu#047).
    adc: &'static [u32],
    /// GPIOs with a DAC output (emu#074).
    dac: &'static [u32],
    /// GPIOs with a channel of the touch sensor (emu#074).
    touch: &'static [u32],
    /// Inputs latched at the rising edge of `EN` (emu#023); empty: no `EN`.
    /// Reference data only since emu#046: every GPIO sends its level, QEMU
    /// latches the strapping pins itself.
    #[cfg_attr(not(test), allow(dead_code))]
    strapping: &'static [&'static str],
    /// QEMU device of the eFuses.
    efuse_device: &'static str,
    /// eFuse blocks as QEMU reads them from a file, with this base MAC
    /// address (emu#026).
    efuses: fn([u8; 6]) -> Vec<u8>,
    /// ROM images found or downloaded at start ([`crate::rom`], emu#018
    /// R10, emu#043): searched before `data_dirs`.
    roms: &'static [crate::rom::Rom<'static>],
    /// Development folder of `roms` (`downloads/...`, also looked up in the
    /// package).
    rom_dir: &'static str,
    /// QEMU data folders (`-L`), searched in this order.
    data_dirs: &'static [&'static str],
    uart_tx_pin: fn(&str) -> String,
    /// CPU clock from reset as the QEMU machine sets it up (emu#028);
    /// `None`: not modelled.
    clock_hz: Option<u64>,
}

/// ESP32-S3 (emu#006). No GPIO22 to GPIO25 on this chip; then the chip
/// enable `EN` (CHIP_PU, input only, emu#023).
pub static ESP32S3: Chip = Chip {
    id: "esp32s3",
    name: "ESP32-S3",
    chip_id: 9,
    boot_offset: 0,
    pins: &[
        "GPIO0", "GPIO1", "GPIO2", "GPIO3", "GPIO4", "GPIO5", "GPIO6", "GPIO7", "GPIO8", "GPIO9",
        "GPIO10", "GPIO11", "GPIO12", "GPIO13", "GPIO14", "GPIO15", "GPIO16", "GPIO17", "GPIO18",
        "GPIO19", "GPIO20", "GPIO21", "GPIO26", "GPIO27", "GPIO28", "GPIO29", "GPIO30", "GPIO31",
        "GPIO32", "GPIO33", "GPIO34", "GPIO35", "GPIO36", "GPIO37", "GPIO38", "GPIO39", "GPIO40",
        "GPIO41", "GPIO42", "GPIO43", "GPIO44", "GPIO45", "GPIO46", "GPIO47", "GPIO48", "EN",
    ],
    uart_pins: &[("GPIO43", "GPIO44"), ("GPIO17", "GPIO18")],
    uart_routing: true,
    input_only: &[],
    adc: &[
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, // ADC1
        11, 12, 13, 14, 15, 16, 17, 18, 19, 20, // ADC2
    ],
    dac: &[],
    touch: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14],
    // emu#023 R1: GPIO0 and GPIO46 (boot mode), GPIO45 (VDD_SPI), GPIO3
    // (JTAG source).
    strapping: &["GPIO0", "GPIO3", "GPIO45", "GPIO46"],
    efuse_device: "nvram.esp32s3.efuse",
    efuses: esp32s3_efuses,
    // The ROM is not shipped in the package (emu#018 R10).
    roms: &[crate::rom::ESP32S3_ROM],
    rom_dir: BIOS_DIR,
    data_dirs: &[BIOS_DIR],
    uart_tx_pin: esp32s3_uart_tx_pin,
    // SYSTEM_SYSCLK_CONF and SYSTEM_CPU_PER_CONF at reset of the QEMU
    // clock model: PLL, CPU 80 MHz.
    clock_hz: Some(80_000_000),
};

/// ESP32 (emu#021). The 34 GPIOs of the ESP32 Series Datasheet v5.3, Table
/// 2-1 (chip matrix `bridge/data/matrix/esp32.toml`, emu#078); GPIO20 of
/// ESP-IDF's `SOC_GPIO_VALID_GPIO_MASK` is a pad of the ESP32-PICO-V3 only.
/// GPIO34 to GPIO39 are inputs only; then the chip enable `EN` (CHIP_PU,
/// emu#048).
pub static ESP32: Chip = Chip {
    id: "esp32",
    name: "ESP32",
    chip_id: 0,
    boot_offset: 0x1000,
    pins: &[
        "GPIO0", "GPIO1", "GPIO2", "GPIO3", "GPIO4", "GPIO5", "GPIO6", "GPIO7", "GPIO8", "GPIO9",
        "GPIO10", "GPIO11", "GPIO12", "GPIO13", "GPIO14", "GPIO15", "GPIO16", "GPIO17", "GPIO18",
        "GPIO19", "GPIO21", "GPIO22", "GPIO23", "GPIO25", "GPIO26", "GPIO27", "GPIO32", "GPIO33",
        "GPIO34", "GPIO35", "GPIO36", "GPIO37", "GPIO38", "GPIO39", "EN",
    ],
    uart_pins: &[
        ("GPIO1", "GPIO3"),
        ("GPIO10", "GPIO9"),
        ("GPIO17", "GPIO16"),
    ],
    // emu#090: UART0 to UART2 through the GPIO matrix, as emu#040.
    uart_routing: true,
    input_only: &["GPIO34", "GPIO35", "GPIO36", "GPIO37", "GPIO38", "GPIO39"],
    adc: &[
        36, 37, 38, 39, 32, 33, 34, 35, // ADC1
        4, 0, 2, 15, 13, 12, 14, 27, 25, 26, // ADC2
    ],
    dac: &[25, 26],
    touch: &[4, 0, 2, 15, 13, 12, 14, 27, 33, 32],
    // emu#048: GPIO0 and GPIO2 (boot mode), GPIO12 (MTDI, flash voltage),
    // GPIO15 (MTDO, ROM log) and GPIO5 (SDIO timing).
    strapping: &["GPIO0", "GPIO2", "GPIO5", "GPIO12", "GPIO15"],
    efuse_device: "nvram.esp32.efuse",
    efuses: esp32_efuses,
    // Not shipped in the package either (emu#043).
    roms: &crate::rom::ESP32_ROMS,
    rom_dir: ESP32_ROM_DIR,
    data_dirs: &[BIOS_DIR],
    uart_tx_pin: esp32_uart_tx_pin,
    // The ESP32 machine has no clock tree model.
    clock_hz: None,
};

/// Size of an eFuse file: more than the blocks of both chips.
const EFUSE_FILE: usize = 1024;

/// Block 0: no USB download modes, as the machine sets them without a file
/// (emu#023). Block 1 starts with the MAC address, last byte first.
fn esp32s3_efuses(mac: [u8; 6]) -> Vec<u8> {
    let mut out = vec![0; EFUSE_FILE];
    let bits: u32 = 1 << (132 - 128) | 1 << (159 - 128);
    out[16..20].copy_from_slice(&bits.to_le_bytes());
    for (slot, byte) in out[24..30].iter_mut().zip(mac.iter().rev()) {
        *slot = *byte;
    }
    out
}

/// Block 0, words 1 and 2: MAC address, last byte first, then its CRC-8.
fn esp32_efuses(mac: [u8; 6]) -> Vec<u8> {
    let mut out = vec![0; EFUSE_FILE];
    for (slot, byte) in out[4..10].iter_mut().zip(mac.iter().rev()) {
        *slot = *byte;
    }
    out[10] = crc8(&mac);
    out
}

/// CRC-8 of the MAC address in the eFuses: polynomial 0x31, reflected.
fn crc8(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0, |crc, byte| {
        (0..8).fold(crc ^ byte, |crc, _| {
            if crc & 1 == 1 {
                (crc >> 1) ^ 0x8c
            } else {
                crc >> 1
            }
        })
    })
}

fn gpio_name(field: &str) -> String {
    format!("GPIO{field}")
}

/// TX pin of UART `field`; `U<n>TXD` for a UART without default pins.
fn uart_tx_pin(chip: &Chip, field: &str) -> String {
    match field
        .parse::<usize>()
        .ok()
        .and_then(|uart| chip.uart_pins.get(uart))
    {
        Some((tx, _)) => (*tx).to_string(),
        None => format!("U{field}TXD"),
    }
}

fn esp32s3_uart_tx_pin(field: &str) -> String {
    uart_tx_pin(&ESP32S3, field)
}

fn esp32_uart_tx_pin(field: &str) -> String {
    uart_tx_pin(&ESP32, field)
}

/// `EMU018`: the firmware file cannot be read (emu#062).
pub fn unreadable(path: &Path, error: &std::io::Error) -> Error {
    Error::FlashFile {
        text: format!("firmware '{}' cannot be read: {error}", path.display()),
    }
}

/// Checks a flash image for `chip`: size 2, 4, 8 or 16 MiB (QEMU's flash
/// model), the bootloader image header at its flash offset (ESP32-S3 0,
/// ESP32 0x1000): magic 0xE9 and the chip ID in the extended header (offset
/// 12): 9 ESP32-S3, 0 ESP32. An ELF file and a file that cannot be read have
/// their own texts (emu#062), all `EMU018`.
pub fn check_flash_image(chip: &Chip, path: &Path) -> Result<(), Error> {
    let invalid = || Error::FlashImage {
        path: path.display().to_string(),
        chip: chip.name,
    };
    let unreadable = |error: std::io::Error| unreadable(path, &error);
    let mut file = File::open(path).map_err(unreadable)?;
    let size = file.metadata().map_err(unreadable)?.len();
    let mut start = Vec::new();
    (&mut file)
        .take(4)
        .read_to_end(&mut start)
        .map_err(unreadable)?;
    if start == *b"\x7fELF" {
        return Err(Error::FlashFile {
            text: format!(
                "firmware '{}' is an ELF file; target '{}' needs the flash image (.bin)",
                path.display(),
                chip.id
            ),
        });
    }
    if ![2u64, 4, 8, 16].iter().any(|mib| size == mib << 20) {
        return Err(invalid());
    }
    let mut header = [0u8; 16];
    file.seek(SeekFrom::Start(chip.boot_offset))
        .and_then(|_| file.read_exact(&mut header))
        .map_err(|_| invalid())?;
    let chip_id = u16::from_le_bytes([header[12], header[13]]);
    if header[0] != 0xE9 || chip_id != chip.chip_id {
        return Err(invalid());
    }
    Ok(())
}

/// File for one QEMU: flash image padded with `0xFF` to the module's flash
/// size, or eFuses; removed when dropped (after QEMU ended: field order in
/// [`Qemu`] and [`RadioBoard`]).
#[derive(Debug)]
struct TempFile(PathBuf);

impl TempFile {
    fn new(kind: &str, data: &[u8]) -> Result<Self, Error> {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let name = format!("lohuwika-emu-{kind}-{}-{n}.bin", std::process::id());
        let file = Self(std::env::temp_dir().join(name));
        File::create(&file.0)
            .and_then(|mut out| out.write_all(data))
            .map_err(|error| Error::CannotStart {
                program: PROGRAM.to_string(),
                reason: format!("cannot write '{}': {error}", file.0.display()),
            })?;
        Ok(file)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Flash file for QEMU: `firmware` itself, or a copy padded to the flash
/// size of `module` (emu#022 R2). `EMU043` if the image is larger.
fn module_flash(
    firmware: &Path,
    module: Option<&Module>,
) -> Result<(PathBuf, Option<TempFile>), Error> {
    let Some(module) = module else {
        return Ok((firmware.to_path_buf(), None));
    };
    let mut data = std::fs::read(firmware).map_err(|error| Error::CannotStart {
        program: PROGRAM.to_string(),
        reason: format!("cannot read '{}': {error}", firmware.display()),
    })?;
    let flash = module.flash_bytes();
    let size = data.len() as u64;
    if size > flash {
        return Err(Error::FlashTooLarge {
            path: firmware.display().to_string(),
            size,
            module: module.name.clone(),
            flash,
        });
    }
    if size == flash {
        return Ok((firmware.to_path_buf(), None));
    }
    data.resize(flash as usize, 0xFF);
    let copy = TempFile::new("flash", &data)?;
    Ok((copy.0.clone(), Some(copy)))
}

/// QEMU arguments for the PSRAM of `module` (emu#022 R2): `-m` with the
/// size (none: no PSRAM, as without a module), octal PSRAM on the SPI bus
/// with `is_octal`.
fn psram_args(module: Option<&Module>) -> Vec<String> {
    let Some(module) = module else {
        return Vec::new();
    };
    match (module.emulated_psram_mib(), module.psram_mode) {
        (0, _) | (_, PsramMode::None) => Vec::new(),
        (mib, mode) => {
            let mut args = vec!["-m".to_string(), format!("{mib}M")];
            if mode == PsramMode::Octal {
                args.extend(["-global".to_string(), "ssi_psram.is_octal=true".to_string()]);
            }
            args
        }
    }
}

/// Wi-Fi of one QEMU endpoint on the simulated medium (emu#025): the
/// world with this endpoint's radio node, the simulated access points and
/// idle other nodes.
pub struct Wifi {
    world: World,
    node: String,
    /// Times of the falling edges of `EN` still to come (emu#072).
    en_low: VecDeque<u64>,
    /// Log file per phone (emu#027); no entry: stderr.
    logs: Vec<(String, File)>,
    /// Further boards (emu#026).
    boards: Vec<RadioBoard>,
}

/// A further board on the medium (emu#026): its own QEMU, only radio and the
/// output of UART0.
struct RadioBoard {
    id: String,
    chip: &'static Chip,
    child: LineChild,
    /// Dropped after `child`.
    _efuses: TempFile,
    log: Option<File>,
    /// UART0 output without its line end yet (stderr only).
    line: Vec<u8>,
}

impl RadioBoard {
    /// `base`: folder of the co-simulation file; `chip`: without `target`.
    fn start(base: &Path, board: &Board, chip: &'static Chip) -> Result<Self, Error> {
        let id = board.node.id.clone();
        let chip = match board.target.as_deref() {
            Some("esp32") => &ESP32,
            Some(_) => &ESP32S3,
            None => chip,
        };
        let failed = |error: Error| board_error(&id, &error);
        let firmware = base.join(&board.firmware);
        check_files(chip, &firmware).map_err(failed)?;
        let efuses = TempFile::new("efuse", &(chip.efuses)(board.mac)).map_err(failed)?;
        let child = start_child(chip, &firmware, &[], true, Some(&efuses)).map_err(failed)?;
        let log = match &board.log {
            None => None,
            Some(log) => {
                let path = base.join(log);
                let file = File::create(&path).map_err(|error| Error::Radio {
                    code: "EMU074",
                    text: format!(
                        "cannot write log '{}' of radio board '{id}': {error}",
                        path.display()
                    ),
                })?;
                Some(file)
            }
        };
        Ok(Self {
            id,
            chip,
            child,
            _efuses: efuses,
            log,
            line: Vec::new(),
        })
    }

    /// Runs to `time`; firmware messages of the run: (time, text).
    fn run(&mut self, time: SimTime) -> Result<Vec<(u64, String)>, Error> {
        loop {
            match self.child.advance(time) {
                Ok(Stop::Reached(_)) => return Ok(self.child.take_wifi()),
                Ok(Stop::Uart(uart)) if uart.pin == self.chip.uart_pins[0].0 => {
                    self.write(&uart.data);
                }
                Ok(_) => {}
                Err(error) => return Err(board_error(&self.id, &error)),
            }
        }
    }

    fn write(&mut self, data: &[u8]) {
        let id = &self.id;
        if let Some(log) = &mut self.log {
            if let Err(error) = log.write_all(data) {
                eprintln!("warning EMU074: cannot write log of radio board '{id}': {error}");
                self.log = None;
            }
            return;
        }
        for byte in data {
            if *byte == b'\n' {
                let text = String::from_utf8_lossy(&self.line);
                eprintln!("{id}: {}", text.trim_end_matches('\r'));
                self.line.clear();
            } else {
                self.line.push(*byte);
            }
        }
    }
}

/// What a QEMU run gave the Wi-Fi world: a firmware message (hex) or a
/// sleep change of the chip (emu#073).
enum Change {
    Message(String),
    Sleep(String),
}

impl Change {
    /// Order at the same time.
    fn rank(&self) -> u8 {
        match self {
            Self::Sleep(state) if state == "active" => 0,
            Self::Message(_) => 1,
            Self::Sleep(_) => 2,
        }
    }
}

/// A line with its time in ps.
type Timed = (u64, String);

/// Adds the `wifi` lines `messages` and the `sleep` lines `sleeps` of `node`.
fn add_changes(
    changes: &mut Vec<(String, u64, Change)>,
    node: &str,
    messages: Vec<Timed>,
    sleeps: Vec<Timed>,
) {
    let messages = messages.into_iter().map(|(t, m)| (t, Change::Message(m)));
    let sleeps = sleeps.into_iter().map(|(t, s)| (t, Change::Sleep(s)));
    changes.extend(
        messages
            .chain(sleeps)
            .map(|(t, c)| (node.to_string(), t, c)),
    );
}

fn board_error(id: &str, error: &Error) -> Error {
    Error::Radio {
        code: "EMU073",
        text: format!("radio board '{id}': {} {error}", error.code()),
    }
}

/// Script and log of the phone `central`; paths relative to `base`.
fn load_phone(base: &Path, central: BleCentral) -> Result<(Node, Vec<Step>, Option<File>), Error> {
    let error = |code: &'static str, text: String| Error::Radio { code, text };
    let path = base.join(&central.script);
    let shown = path.display();
    let text = std::fs::read_to_string(&path)
        .map_err(|e| error("EMU081", format!("cannot read ble script '{shown}': {e}")))?;
    let steps = script::parse(&text).map_err(|(line, reason)| {
        error(
            "EMU081",
            format!("ble script '{shown}' line {line}: {reason}"),
        )
    })?;
    let log = match &central.log {
        None => None,
        Some(log) => {
            let path = base.join(log);
            let file = File::create(&path).map_err(|e| {
                let shown = path.display();
                error("EMU084", format!("cannot write ble log '{shown}': {e}"))
            })?;
            Some(file)
        }
    };
    Ok((central.node, steps, log))
}

impl std::fmt::Debug for Wifi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Wifi").field("node", &self.node).finish()
    }
}

fn radio_options(text: String) -> Error {
    Error::Radio {
        code: "EMU072",
        text,
    }
}

impl Wifi {
    /// Reads `[radio]` and `[[radio.ap]]` of the co-simulation file
    /// `path`. `node`: radio node of this endpoint; `None`: the only
    /// `[[radio.node]]`.
    ///
    /// `chip`: of this endpoint; `[[radio.board]]` without `target` uses it
    /// too. Their emulators start here.
    pub fn load(path: &Path, node: Option<&str>, chip: &'static Chip) -> Result<Self, Error> {
        let text = std::fs::read_to_string(path).map_err(|error| RadioError::Read {
            path: path.display().to_string(),
            reason: error.to_string(),
        })?;
        let mut config = RadioConfig::parse(&text)?.unwrap_or_default();
        let aps = AccessPoint::parse(&text)?;
        let node = match node {
            Some(node) => node.to_string(),
            None => match config.nodes.as_slice() {
                [only] => only.id.clone(),
                nodes => {
                    return Err(radio_options(format!(
                        "'{}' has {} radio nodes; choose one with '--radio-node <id>'",
                        path.display(),
                        nodes.len()
                    )));
                }
            },
        };
        let base = path.parent().unwrap_or(Path::new(""));
        let mut phones = Vec::new();
        let mut logs = Vec::new();
        for central in BleCentral::parse(&text)? {
            let (node, steps, log) = load_phone(base, central)?;
            logs.extend(log.map(|file| (node.id.clone(), file)));
            phones.push((node, steps));
        }
        let boards = Board::parse(&text)?;
        // An unknown `node` is not one of the boards.
        if !config.nodes.iter().any(|n| n.id == node) {
            return Err(RadioError::UnknownNode { id: node }.into());
        }
        config.nodes.extend(boards.iter().map(|b| b.node.clone()));
        let mut emulators = vec![node.as_str()];
        emulators.extend(boards.iter().map(|b| b.node.id.as_str()));
        let world = World::with_phones(config, aps, phones, &emulators)?;
        let boards = boards
            .iter()
            .map(|board| RadioBoard::start(base, board, chip))
            .collect::<Result<_, _>>()?;
        let mut wifi = Self {
            world,
            node,
            en_low: VecDeque::new(),
            logs,
            boards,
        };
        wifi.warn();
        Ok(wifi)
    }

    /// Warnings to stderr, log lines of the phones to their files or stderr.
    fn warn(&mut self) {
        for (node, line) in self.world.take_ble_log() {
            let Some(at) = self.logs.iter().position(|(id, _)| *id == node) else {
                eprintln!("{line}");
                continue;
            };
            if let Err(error) = writeln!(self.logs[at].1, "{line}") {
                eprintln!("warning EMU084: cannot write ble log of '{node}': {error}");
                self.logs.remove(at);
            }
        }
        for (code, text) in self.world.take_warnings() {
            eprintln!("warning {code}: {text}");
        }
    }
}

fn check_files(chip: &Chip, firmware: &Path) -> Result<(), Error> {
    require_files(chip.id, "esp32", &[Path::new(PROGRAM)])?;
    check_flash_image(chip, firmware)
}

/// QEMU for `chip` with the flash file `flash`, waiting at time 0. `efuses`:
/// file with the eFuse blocks; `None`: all 0.
fn start_child(
    chip: &'static Chip,
    flash: &Path,
    psram: &[String],
    radio: bool,
    efuses: Option<&TempFile>,
) -> Result<LineChild, Error> {
    // snapshot=on: flash writes of the guest (ROM download, NVS) stay in
    // QEMU and never change the firmware file (emu#023).
    let drive = format!("file={},if=mtd,format=raw,snapshot=on", flash.display());
    let icount = format!("shift={ICOUNT_SHIFT},sleep=off,align=off");
    // ROM images: from their variable, the development folder, the cache or
    // a download (emu#018 R10, emu#043); the package does not ship them.
    // Searched first, then the data folders of the chip, found next to the
    // program (R7).
    let mut dirs: Vec<PathBuf> = Vec::new();
    for rom in chip.roms {
        let dir = crate::rom::find(
            rom,
            &crate::rom::Lookup {
                env: std::env::var_os(rom.env).map(PathBuf::from),
                build_dir: Some(crate::paths::resolve(chip.rom_dir)),
                cache: crate::paths::cache_dir(),
                download: &|file| crate::rom::curl_download_from(rom.url, file),
            },
        )?;
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    dirs.extend(chip.data_dirs.iter().map(|dir| crate::paths::resolve(dir)));
    let dirs: Vec<String> = dirs.iter().map(|dir| dir.display().to_string()).collect();
    let mut args = vec![
        "-M",
        chip.id,
        "-display",
        "none",
        "-monitor",
        "none",
        "-serial",
        "null",
        "-nic",
        "none",
        // A guest reset (panic, watchdog, esp_restart) ends QEMU instead
        // of starting the firmware again unseen: EMU010 during the run.
        "-no-reboot",
        // qemu_log ("Adding SPI flash device") off stderr.
        "-D",
        NULL_DEVICE,
    ];
    for dir in &dirs {
        args.extend(["-L", dir.as_str()]);
    }
    let object = if radio {
        "lohuwika-emu,id=lohuwika,wifi=on"
    } else {
        "lohuwika-emu,id=lohuwika"
    };
    args.extend(["-drive", &drive, "-icount", &icount, "-object", object]);
    args.extend(psram.iter().map(String::as_str));
    let efuse_args = efuses.map(|file| {
        [
            format!(
                "file={},if=none,id=efuses,format=raw,snapshot=on",
                file.0.display()
            ),
            format!("driver={},property=drive,value=efuses", chip.efuse_device),
        ]
    });
    if let Some([drive, global]) = &efuse_args {
        args.extend(["-drive", drive, "-global", global]);
    }
    let wire = Wire {
        program: PROGRAM,
        unit_ps: 1,
        pin_name: gpio_name,
        uart_pin: chip.uart_tx_pin,
    };
    LineChild::start(wire, args, chip.pins)
}

#[derive(Debug)]
pub struct Qemu {
    chip: &'static Chip,
    child: LineChild,
    /// Dropped after `child`: QEMU has ended then.
    _flash: Option<TempFile>,
    module: Option<&'static Module>,
    watch: Watch,
    wifi: Option<Wifi>,
    /// The engine wants `power` and there is a Wi-Fi device (emu#064).
    radio_power: bool,
}

impl Qemu {
    /// Starts QEMU for `chip` with the flash image `firmware` and waits for
    /// `ready`. `module`: flash and PSRAM size (emu#022); `None`: flash of
    /// the image size, no PSRAM. With `wifi` the device `lohuwika-wifi` is
    /// added and its messages run through the Wi-Fi world (emu#025).
    pub fn start(
        chip: &'static Chip,
        firmware: &Path,
        module: Option<&'static Module>,
        wifi: Option<Wifi>,
        endurance: Option<crate::target::FlashEndurance>,
    ) -> Result<Self, Error> {
        check_files(chip, firmware)?;
        if let Some(module) = module {
            crate::module::check_module_target(module, chip.id)?;
        }
        let (flash, flash_copy) = module_flash(firmware, module)?;
        let mut child = start_child(chip, &flash, &psram_args(module), wifi.is_some(), None)?;
        // emu#028: the CPU runs from reset; QEMU reports the changes.
        child.report_first(PowerEvent::cpu(SimTime::default(), "active", chip.clock_hz));
        if let Some(endurance) = endurance {
            // emu#050: before the first run; the core counts every erase.
            let action = if endurance.error { "error" } else { "warn" };
            child.send(&format!("endurance {} {action}", endurance.cycles))?;
        }
        Ok(Self {
            chip,
            child,
            _flash: flash_copy,
            module,
            watch: Watch::default(),
            wifi,
            radio_power: false,
        })
    }

    /// `advance` with Wi-Fi: QEMU stops at every time the world needs;
    /// firmware messages go to the world, its events back as pending
    /// `wifi` inputs at their time.
    fn advance_wifi(&mut self, until: SimTime) -> Result<Stop, Error> {
        loop {
            let Some(wifi) = &mut self.wifi else {
                return self.child.advance(until);
            };
            let now = self.child.now().as_ps();
            // emu#072: QEMU also stops where `EN` falls. An edge at the
            // current time is due before QEMU runs.
            let en_low = wifi.en_low.front().copied();
            let step = (!wifi.boards.is_empty()).then_some(now + BOARD_STEP_PS);
            let next = [wifi.world.next_event(), en_low, step]
                .into_iter()
                .flatten()
                .min();
            let stop = if en_low.is_some_and(|t| t <= now) {
                Stop::Reached(self.child.now())
            } else {
                let target = match next {
                    Some(t) if t < until.as_ps() => SimTime::from_ps(t.max(now + 1)),
                    _ => until,
                };
                self.child.advance(target)?
            };
            let reached = self.child.now().as_ps();
            let mut messages = Vec::new();
            let (own, sleeps) = (self.child.take_wifi(), self.child.take_sleeps());
            add_changes(&mut messages, &wifi.node, own, sleeps);
            for board in &mut wifi.boards {
                let sent = board.run(SimTime::from_ps(reached))?;
                add_changes(&mut messages, &board.id, sent, board.child.take_sleeps());
            }
            // Same time: a wake-up first, a sleep after the messages.
            messages.sort_by_key(|(_, time, change)| (*time, change.rank()));
            for (node, time, change) in messages {
                match change {
                    Change::Message(text) => match unhex(&text) {
                        Some(bytes) => wifi.world.command(&node, time, &bytes)?,
                        None => {
                            eprintln!("warning EMU071: wifi line from QEMU is no hex: '{text}'");
                        }
                    },
                    // emu#073: deep sleep is as `EN` low.
                    Change::Sleep(state) => match state.as_str() {
                        "light_sleep" => wifi.world.light_sleep(&node, time)?,
                        "deep_sleep" => wifi.world.power_off(&node, time)?,
                        _ => wifi.world.wake(&node, time)?,
                    },
                }
            }
            wifi.world.run_until(reached.max(wifi.world.now()))?;
            let mut fell = false;
            while let Some(t) = wifi.en_low.pop_front_if(|t| *t <= reached) {
                wifi.world.power_off(&wifi.node, t)?;
                fell = true;
            }
            wifi.warn();
            // emu#064: radio states of this node among QEMU's own outputs.
            let mut states = wifi.world.take_radio_states();
            states.retain(|change| self.radio_power && change.node == wifi.node);
            let mut lines = Vec::new();
            for output in wifi.world.take_events() {
                let time = output.time_ps.max(reached);
                let line = format!("wifi {time} {}", hex(&output.event.encode()));
                if output.node == wifi.node {
                    lines.push(line);
                } else if let Some(board) = wifi.boards.iter_mut().find(|b| b.id == output.node) {
                    let sent = board.child.send(&line);
                    sent.map_err(|error| board_error(&board.id, &error))?;
                }
            }
            for line in lines {
                self.child.send(&line)?;
            }
            if !states.is_empty() {
                self.child.put_back(stop);
                for change in states {
                    self.child
                        .insert_power(radio_power(change.time_ps, change.state));
                }
                continue;
            }
            match stop {
                // After an edge at the current time QEMU has not run yet.
                Stop::Reached(_) if reached < until.as_ps() || fell => {}
                other => return Ok(other),
            }
        }
    }
}

impl Adapter for Qemu {
    fn pins(&self) -> &[String] {
        self.child.pins()
    }

    fn stopper(&self) -> Option<crate::Stopper> {
        Some(self.child.stopper())
    }

    fn now(&self) -> SimTime {
        self.child.now()
    }

    fn level(&self, pin: &str) -> Result<Level, Error> {
        self.child.level(pin)
    }

    fn advance(&mut self, until: SimTime) -> Result<Stop, Error> {
        let stop = if self.wifi.is_some() {
            self.advance_wifi(until)?
        } else {
            // emu#073: a `sleep` line stops the run; only the Wi-Fi world
            // needs it.
            loop {
                let stop = self.child.advance(until)?;
                let slept = !self.child.take_sleeps().is_empty();
                if !(slept && matches!(stop, Stop::Reached(_)) && self.child.now() < until) {
                    break stop;
                }
            }
        };
        // UART0 TX: `lohuwika_mem` report lines (emu#022 R4).
        if let Stop::Uart(uart) = &stop
            && self
                .chip
                .uart_pins
                .first()
                .is_some_and(|(tx, _)| *tx == uart.pin)
        {
            self.watch.feed(&uart.data);
        }
        Ok(stop)
    }

    fn caps(&self, pin: &str) -> PinCaps {
        pin_caps(self.chip, self.module, pin)
    }

    fn run_report(&self) -> Option<RunReport> {
        Some(self.watch.report(self.module))
    }

    fn input_edge(&mut self, time: SimTime, pin: &str, level: Level) -> Result<(), Error> {
        // emu#046: every GPIO; QEMU's GPIO model takes the level (GPIO_IN,
        // interrupts), which also latches the strapping pins at EN.
        let field = match pin {
            "EN" if has_en(self.chip) => "EN",
            _ if gpio_number(pin).is_some() => &pin["GPIO".len()..],
            _ => return Ok(()),
        };
        if field == "EN"
            && level == Level::Low
            && let Some(wifi) = &mut self.wifi
        {
            wifi.en_low.push_back(time.as_ps());
        }
        let level = u8::from(level == Level::High);
        self.child
            .send(&format!("input {} {field} {level}", time.as_ps()))
    }

    fn pin_refused(&self, pin: &str) -> Option<String> {
        let module = self.module?;
        if let Some(part) = module_use(module, pin) {
            return Some(format!(
                "{pin} is used by the {part} of module '{}'",
                module.name
            ));
        }
        module_lacks(module, pin).then(|| format!("{pin} has no pin on module '{}'", module.name))
    }

    fn output_refused(&self, pin: &str) -> Option<String> {
        self.chip
            .input_only
            .contains(&pin)
            .then(|| format!("{pin} is input-only on {}", self.chip.id))
    }

    fn uart_receiver(&self, pin: &str) -> bool {
        uart_receiver(self.chip, pin)
    }

    fn capabilities(&self) -> Vec<String> {
        ["dac", "power", "pwm", "sample", "touch", "uart"]
            .into_iter()
            .filter(|name| *name != "dac" || !self.chip.dac.is_empty())
            .map(str::to_string)
            .collect()
    }

    fn dac(&self, pin: &str) -> bool {
        has_function(self.chip.dac, self.module, pin)
    }

    fn touch(&self, pin: &str) -> bool {
        has_function(self.chip.touch, self.module, pin)
    }

    fn input_touch(&mut self, time: SimTime, pin: &str, touched: bool) -> Result<(), Error> {
        let Some(gpio) = gpio_number(pin) else {
            return Ok(());
        };
        let touched = u8::from(touched);
        self.child
            .send(&format!("touch {} {gpio} {touched}", time.as_ps()))
    }

    fn map_adc(&mut self, pins: &[String]) -> Result<(), Error> {
        let mut line = "adc".to_string();
        for pin in pins.iter().filter_map(|pin| gpio_number(pin)) {
            line.push_str(&format!(" {pin}"));
        }
        self.child.send(&line)
    }

    fn value(&mut self, volts: f64) -> Result<(), Error> {
        self.child.close_sample()?;
        self.child.send(&format!("value {}", microvolts(volts)))
    }

    /// WAITI changes often (FreeRTOS idle): QEMU reports power states only
    /// when the engine wants them.
    fn enable_power(&mut self) -> Result<(), Error> {
        if self.wifi.is_some() {
            // emu#064: the radio is off until `esp_wifi_start`.
            self.radio_power = true;
            self.child.insert_power(radio_power(0, "off"));
        }
        self.child.send("power 1")
    }

    fn input_uart(&mut self, uart: &UartEvent) -> Result<(), Error> {
        let frame_ps = frame_bits(&uart.format) * 1_000_000_000_000 / uart.baud.max(1);
        if self.chip.uart_routing {
            // emu#040: QEMU picks the UART that listens on the pin at the
            // byte's time (EMU013 once per pin if none does).
            let Some(gpio) = gpio_number(&uart.pin) else {
                return Ok(());
            };
            for (offset, byte) in uart.data.iter().enumerate() {
                let time = uart.time.as_ps() + offset as u64 * frame_ps;
                self.child.send(&format!("rx {time} {gpio} {byte}"))?;
            }
            return Ok(());
        }
        let Some(index) = self
            .chip
            .uart_pins
            .iter()
            .position(|(_, rx)| *rx == uart.pin)
        else {
            return Ok(());
        };
        for (offset, byte) in uart.data.iter().enumerate() {
            let time = uart.time.as_ps() + offset as u64 * frame_ps;
            self.child.send(&format!("uart {time} {index} {byte}"))?;
        }
        Ok(())
    }

    fn discard_inputs_after(&mut self, time: SimTime) -> Result<(), Error> {
        if let Some(wifi) = &mut self.wifi {
            wifi.en_low.retain(|t| *t <= time.as_ps());
        }
        self.child.send(&format!("discard {}", time.as_ps()))
    }
}

/// Node voltage for the `value` line; beyond +-100 V: the limit, NaN: 0.
fn microvolts(volts: f64) -> i64 {
    (volts.clamp(-100.0, 100.0) * 1e6).round() as i64
}

/// State of domain `radio` (emu#064), without clock and detail.
fn radio_power(time_ps: u64, state: &str) -> PowerEvent {
    PowerEvent {
        time: SimTime::from_ps(time_ps),
        domain: "radio".to_string(),
        state: state.to_string(),
        clock_hz: None,
        detail: None,
    }
}

/// GPIO number of `GPIO<n>`.
fn gpio_number(pin: &str) -> Option<u32> {
    pin.strip_prefix("GPIO")?.parse().ok()
}

/// A `uart` input on `pin` may reach a UART: with matrix routing every
/// GPIO (the firmware picks the pin at run time), else the default RX pins.
fn uart_receiver(chip: &Chip, pin: &str) -> bool {
    if chip.uart_routing {
        gpio_number(pin).is_some()
    } else {
        chip.uart_pins.iter().any(|(_, rx)| *rx == pin)
    }
}

/// The chip has the `EN` input (ESP32-S3 emu#023, ESP32 emu#048).
fn has_en(chip: &Chip) -> bool {
    chip.pins.contains(&"EN")
}

/// [`Module::reserved`] for a pin name.
fn module_use(module: &Module, pin: &str) -> Option<&'static str> {
    module.reserved(gpio_number(pin)?)
}

/// [`Module::has_no_pin`] for a pin name.
fn module_lacks(module: &Module, pin: &str) -> bool {
    gpio_number(pin).is_some_and(|gpio| module.has_no_pin(gpio))
}

/// `EN` and input-only pins have no output; `EN` and every GPIO pad are
/// inputs (emu#046). Pins that `module` uses itself (emu#049) or has no pin
/// for (emu#085) offer nothing.
fn pin_caps(chip: &Chip, module: Option<&Module>, pin: &str) -> PinCaps {
    if !free_on_module(module, pin) {
        return PinCaps::default();
    }
    let en = pin == "EN" && has_en(chip);
    let gpio = chip.pins.contains(&pin) && gpio_number(pin).is_some();
    PinCaps {
        output: !en && !chip.input_only.contains(&pin),
        input: en || gpio,
        adc: gpio_number(pin).is_some_and(|gpio| chip.adc.contains(&gpio)),
    }
}

/// `pin` is one of `gpios` and free on `module` (emu#074: DAC, touch).
fn has_function(gpios: &[u32], module: Option<&Module>, pin: &str) -> bool {
    gpio_number(pin).is_some_and(|gpio| gpios.contains(&gpio)) && free_on_module(module, pin)
}

/// `module` has `pin` and does not use it itself; `true` for the bare chip.
fn free_on_module(module: Option<&Module>, pin: &str) -> bool {
    module.is_none_or(|module| module_use(module, pin).is_none() && !module_lacks(module, pin))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_and_uart_names() {
        assert_eq!(gpio_name("2"), "GPIO2");
        assert_eq!(esp32s3_uart_tx_pin("0"), "GPIO43");
        assert_eq!(esp32s3_uart_tx_pin("1"), "GPIO17");
        assert_eq!(esp32s3_uart_tx_pin("2"), "U2TXD");
        assert!(ESP32S3.pins.contains(&"GPIO2") && !ESP32S3.pins.contains(&"GPIO22"));
        assert_eq!(frame_bits("8N1"), 10);
        assert_eq!(frame_bits("8E2"), 12);
        assert_eq!(frame_bits("7O1"), 10);
    }

    /// emu#018 R1: the log goes to a null device that exists on this system
    /// (`/dev/null` is no file on Windows: QEMU stopped with "could not open").
    #[test]
    fn log_goes_to_the_null_device_of_this_system() {
        let device = std::fs::OpenOptions::new().write(true).open(NULL_DEVICE);
        assert!(device.is_ok(), "{NULL_DEVICE}: {device:?}");
        assert_eq!(NULL_DEVICE == "NUL", cfg!(windows));
    }

    /// emu#018 R1: the program name has the suffix of this system, so the
    /// availability check (`Path::exists`) finds `qemu-system-xtensa.exe`.
    #[test]
    fn program_has_the_executable_suffix_of_this_system() {
        let suffix = std::env::consts::EXE_SUFFIX;
        assert!(
            PROGRAM.ends_with(&format!("qemu-system-xtensa{suffix}")),
            "{PROGRAM}"
        );
    }

    #[test]
    fn esp32_pins_and_uart_names() {
        // emu#021 R1: the datasheet GPIOs, UART0 to UART2 default pins.
        // TC-048-2: and `EN` (emu#048). TC-078-1: 35 pins, GPIO20 missing
        // (ESP32 Series Datasheet v5.3, Table 2-1: 34 GPIOs, no GPIO20).
        assert_eq!(ESP32.pins.len(), 35);
        assert_eq!(ESP32.pins.last(), Some(&"EN"));
        for pin in ["GPIO0", "GPIO19", "GPIO21", "GPIO33", "GPIO39"] {
            assert!(ESP32.pins.contains(&pin), "{pin}");
        }
        for pin in ["GPIO20", "GPIO24", "GPIO28", "GPIO31", "GPIO40"] {
            assert!(!ESP32.pins.contains(&pin), "{pin}");
        }
        assert_eq!(esp32_uart_tx_pin("0"), "GPIO1");
        assert_eq!(esp32_uart_tx_pin("1"), "GPIO10");
        assert_eq!(esp32_uart_tx_pin("2"), "GPIO17");
        assert_eq!(esp32_uart_tx_pin("3"), "U3TXD");
        assert!(ESP32.input_only.iter().all(|pin| ESP32.pins.contains(pin)));
    }

    #[test]
    fn uart_receivers_follow_the_routing() {
        // emu#040, emu#090: both chips route UART RX through the GPIO
        // matrix, any GPIO may receive; EN never does.
        for pin in ["GPIO44", "GPIO18", "GPIO46", "GPIO3", "GPIO2"] {
            assert!(uart_receiver(&ESP32S3, pin), "{pin}");
        }
        for pin in ["GPIO3", "GPIO9", "GPIO16", "GPIO4", "GPIO23", "GPIO39"] {
            assert!(uart_receiver(&ESP32, pin), "{pin}");
        }
        for chip in [&ESP32S3, &ESP32] {
            for pin in ["EN", "GPIO", "GPIOx", "U2RXD"] {
                assert!(!uart_receiver(chip, pin), "{} {pin}", chip.id);
            }
        }
        assert_eq!(gpio_number("GPIO46"), Some(46));
        assert_eq!(gpio_number("EN"), None);
    }

    #[test]
    fn node_voltages_become_microvolts() {
        assert_eq!(microvolts(1.65), 1_650_000);
        assert_eq!(microvolts(-0.3), -300_000);
        // Limits: nothing an ADC input can see.
        assert_eq!(microvolts(1e300), 100_000_000);
        assert_eq!(microvolts(f64::NEG_INFINITY), -100_000_000);
        assert_eq!(microvolts(f64::NAN), 0);
    }

    #[test]
    fn module_sets_flash_and_psram() {
        // emu#022 R2: no module: image as it is, no PSRAM.
        let module = |name| crate::module::find_module(name).unwrap();
        assert!(psram_args(None).is_empty());
        assert!(psram_args(Some(module("esp32-s3-wroom-1-n8"))).is_empty());
        assert_eq!(
            psram_args(Some(module("esp32-s3-wroom-1-n8r2"))),
            ["-m", "2M"]
        );
        assert_eq!(
            psram_args(Some(module("esp32-s3-wroom-1-n8r8"))),
            ["-m", "8M", "-global", "ssi_psram.is_octal=true"]
        );
        // ESP32: QEMU's machine has at most 4 MiB.
        assert_eq!(
            psram_args(Some(module("esp32-wrover-e-n4r8"))),
            ["-m", "4M"]
        );

        let dir =
            std::env::temp_dir().join(format!("lohuwika-emu-flash-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let image = dir.join("four.bin");
        std::fs::write(&image, vec![0xE9u8; 4 << 20]).unwrap();
        let (path, copy) = module_flash(&image, None).unwrap();
        assert_eq!((path.as_path(), copy.is_none()), (image.as_path(), true));
        let (path, copy) = module_flash(&image, Some(module("esp32-s3-wroom-1-n4"))).unwrap();
        assert_eq!((path.as_path(), copy.is_none()), (image.as_path(), true));
        let (path, copy) = module_flash(&image, Some(module("esp32-s3-wroom-1-n8"))).unwrap();
        let padded = std::fs::read(&path).unwrap();
        assert_eq!(padded.len(), 8 << 20);
        assert!(padded[..4 << 20].iter().all(|b| *b == 0xE9));
        assert!(padded[4 << 20..].iter().all(|b| *b == 0xFF));
        drop(copy);
        assert!(!path.exists(), "padded copy left over");
        // Negative: 16 MiB image, 8 MiB module.
        let big = dir.join("sixteen.bin");
        std::fs::write(&big, vec![0u8; 16 << 20]).unwrap();
        let error = module_flash(&big, Some(module("esp32-s3-wroom-1-n8"))).unwrap_err();
        assert_eq!(error.code(), "EMU043");
        assert_eq!(
            error.to_string(),
            format!(
                "flash image '{}' has 16777216 bytes, more than the 8388608 bytes flash of module 'esp32-s3-wroom-1-n8'",
                big.display()
            )
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn en_and_strapping_pins_are_inputs() {
        // emu#023 R1
        assert_eq!(ESP32S3.pins.last(), Some(&"EN"));
        let caps = |chip, pin| {
            let caps = pin_caps(chip, None, pin);
            (caps.output, caps.input)
        };
        assert_eq!(caps(&ESP32S3, "EN"), (false, true));
        // emu#046: strapping, UART and plain GPIOs alike (TC-046-1: was
        // output only for GPIO2, GPIO43, GPIO1 and ESP32 GPIO0).
        for pin in [
            "GPIO0", "GPIO3", "GPIO45", "GPIO46", "GPIO44", "GPIO2", "GPIO43", "GPIO1",
        ] {
            assert_eq!(caps(&ESP32S3, pin), (true, true), "{pin}");
        }
        // TC-048-2: `EN` of the ESP32, as on the ESP32-S3.
        assert_eq!(caps(&ESP32, "EN"), (false, true));
        assert_eq!(caps(&ESP32, "GPIO0"), (true, true));
        assert_eq!(caps(&ESP32, "GPIO36"), (false, true));
        // Negative: pads the chip lacks and other names offer nothing.
        for (chip, pin) in [
            (&ESP32, "GPIO24"),
            (&ESP32S3, "GPIO22"),
            (&ESP32S3, "GPIO49"),
            (&ESP32S3, "U0RXD"),
        ] {
            assert!(!caps(chip, pin).1, "{} {pin}", chip.id);
        }
    }
}

// emu#045: pin functions and modules against the datasheet reference.
#[cfg(test)]
#[path = "qemu_reference.rs"]
mod reference;
