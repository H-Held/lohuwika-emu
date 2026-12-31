// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#079 on the `esp32` and `esp32s3` targets: every function of the chip
//! matrix (`bridge/data/matrix/<chip>.toml`) on every pin it lists, measured
//! from outside. Module of `esp32.rs` (CI job `emulators`). Firmware
//! `examples/<chip>/matrix` (source `examples/components/lohuwika_matrix`):
//! commands `<pin> <function> [args]` on UART0, answers `ok [values]` or
//! `err <reason>` (docs/esp32-matrix-run.md). The host drives and measures
//! the pins; only read-back values of inputs come from the firmware.

use std::collections::BTreeMap;

use lohuwika_emu_bridge::matrix::{self, Function, Matrix};

/// How a matrix cell is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Run,
    /// The emulator cannot do it yet: ignored gap test with this ticket.
    Gap(&'static str),
    /// Not run, with the reason.
    NotRun(&'static str),
}

/// One (GPIO, function) pair of the matrix and how it is counted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub gpio: u32,
    pub function: Function,
    pub status: Status,
}

/// Chip constants of the firmware (`lohuwika_matrix.c`).
pub struct Chip {
    pub id: &'static str,
    /// UART0 TX and RX at reset.
    pub console: (u32, u32),
    /// Driven high before the boot: UART0 moves to `alt`.
    pub select: u32,
    pub alt: (u32, u32),
    /// Second pin of I2C and SPI.
    pub partners: (u32, u32),
    /// Pads the chip lacks (`err no-pin`).
    pub missing: &'static [u32],
}

pub const ESP32: Chip = Chip {
    id: "esp32",
    console: (1, 3),
    select: 33,
    alt: (22, 23),
    partners: (26, 27),
    missing: &[20, 24, 28, 40],
};

pub const ESP32S3: Chip = Chip {
    id: "esp32s3",
    console: (43, 44),
    select: 21,
    alt: (47, 48),
    partners: (38, 39),
    missing: &[22, 25, 49],
};

/// Gap of the emulator for a cell (rule of emu#045 R5): ticket and reason.
/// The cell runs in an ignored test until the ticket is done. No gap is open
/// since emu#090 (2026-12-25); the next one adds its cells here.
pub fn gap(_chip: &str, _gpio: u32, _function: Function) -> Option<&'static str> {
    None
}

/// Closed gap of a cell: the ticket that fixed it. Its gap test still runs
/// these cells (now with status `Run`).
pub fn fixed(chip: &str, gpio: u32, function: Function) -> Option<&'static str> {
    let esp32 = chip == "esp32";
    // ESP32 pads whose pull resistors the RTC IO block sets.
    const RTC_PULLS: [u32; 12] = [0, 2, 4, 12, 13, 14, 15, 25, 26, 27, 32, 33];
    match function {
        _ if esp32 && (gpio == 1 || gpio == 3) => Some(
            "emu#090: UART0 cannot move off GPIO1 and GPIO3 (no UART routes in the ESP32 \
             GPIO matrix), so the console pins cannot be tested",
        ),
        Function::UartTx if esp32 && gpio != 10 => {
            Some("emu#090: UART1 TX stays on GPIO10 (IO_MUX), not on the routed pad")
        }
        Function::UartRx if esp32 && gpio != 9 => {
            Some("emu#090: uart input on a routed pad is refused (P0010 ... has no UART receiver)")
        }
        Function::PullUp if !esp32 || RTC_PULLS.contains(&gpio) => {
            Some("emu#086: an open input with the internal pull-up reads 0")
        }
        Function::OpenDrain => {
            Some("emu#087: open-drain output 1 reads its own 1, not the level of the line")
        }
        Function::I2c => Some("emu#088: no I2C edges on SCL"),
        Function::SpiOut | Function::SpiIn => {
            Some("emu#089: SPI2 master transfers never end, no SCLK edges, MISO not read")
        }
        _ => None,
    }
}

/// Every cell of `matrix` with its status (R3).
pub fn plan(matrix: &Matrix) -> Vec<Cell> {
    matrix
        .cells()
        .into_iter()
        .map(|(gpio, function)| {
            let status = match function {
                Function::Strapping => Status::NotRun("strapping, emu#048"),
                Function::SpiMem | Function::Psram | Function::OctalPsram => {
                    Status::NotRun("attribute")
                }
                _ => gap(&matrix.chip, gpio, function).map_or(Status::Run, Status::Gap),
            };
            Cell {
                gpio,
                function,
                status,
            }
        })
        .collect()
}

/// `(cells, run, ignored, not run)` of a plan.
pub fn counts(cells: &[Cell]) -> (usize, usize, usize, usize) {
    let of = |want: fn(&Status) -> bool| cells.iter().filter(|c| want(&c.status)).count();
    (
        cells.len(),
        of(|s| *s == Status::Run),
        of(|s| matches!(s, Status::Gap(_))),
        of(|s| matches!(s, Status::NotRun(_))),
    )
}

/// Default seed of the random sequence (R4).
pub const SEED: u64 = 79;

/// Seed of `LOHUWIKA_EMU_MATRIX_SEED`, else [`SEED`].
pub fn seed() -> u64 {
    std::env::var("LOHUWIKA_EMU_MATRIX_SEED")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(SEED)
}

/// `count` cells of `cells` in an order from `seed` (xorshift64, Fisher-Yates).
pub fn shuffled(cells: &[Cell], seed: u64, count: usize) -> Vec<Cell> {
    let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut all = cells.to_vec();
    for i in (1..all.len()).rev() {
        let j = (next() % (i as u64 + 1)) as usize;
        all.swap(i, j);
    }
    all.truncate(count);
    all
}

pub fn builtin(chip: &str) -> Matrix {
    matrix::builtin(chip).unwrap().unwrap()
}

/// Per cell: pass, or the failures.
pub type Results = BTreeMap<(u32, &'static str), Vec<String>>;

#[test]
fn every_cell_is_counted() {
    // C5, C10 (R3): n = run + ignored + not run; not run only strapping and
    // the memory bus attributes. TC-074-2: DAC and touch run since emu#074.
    for chip in ["esp32", "esp32s3"] {
        let matrix = builtin(chip);
        let cells = plan(&matrix);
        let (n, run, ignored, not_run) = counts(&cells);
        assert_eq!(n, matrix.cells().len(), "{chip}");
        assert_eq!(n, run + ignored + not_run, "{chip}");
        for cell in &cells {
            if let Status::NotRun(reason) = cell.status {
                let allowed = match cell.function {
                    Function::Strapping => "strapping, emu#048",
                    Function::SpiMem | Function::Psram | Function::OctalPsram => "attribute",
                    other => panic!("{chip}: GPIO{} {other} not run", cell.gpio),
                };
                assert_eq!(reason, allowed, "{chip}: GPIO{}", cell.gpio);
            }
        }
    }
}

#[test]
fn the_pull_up_cells_of_086_run() {
    // emu#086 C3 (R3): no `pull-up` cell is a gap; the cells of its gap test
    // run in the every-cell tests. Negative: a cell outside emu#086 (ESP32
    // GPIO5, a digital pad) is not among them; GPIO1 belongs to emu#090.
    // TC-090-2: GPIO1 and GPIO3 run since emu#090 (were gap emu#090).
    for (chip, want) in [("esp32", 12), ("esp32s3", 45)] {
        let cells = plan(&builtin(chip));
        let pulls: Vec<&Cell> = cells
            .iter()
            .filter(|c| c.function == Function::PullUp)
            .collect();
        let of_086: Vec<&&Cell> = pulls
            .iter()
            .filter(|c| fixed(chip, c.gpio, c.function).is_some_and(|t| t.starts_with("emu#086")))
            .collect();
        assert_eq!(of_086.len(), want, "{chip}");
        for cell in &pulls {
            assert_eq!(
                cell.status,
                Status::Run,
                "{chip}: GPIO{} pull-up",
                cell.gpio
            );
        }
    }
    assert_eq!(fixed("esp32", 5, Function::PullUp), None);
    assert_eq!(fixed("esp32", 4, Function::PullDown), None);
    assert!(fixed("esp32", 1, Function::PullUp).is_some_and(|t| t.starts_with("emu#090")));
    assert_eq!(gap("esp32", 1, Function::PullUp), None);
}

#[test]
fn the_open_drain_cells_of_087_run() {
    // emu#087 R4: no `open-drain` cell is a gap; the cells of its gap test
    // run in the every-cell tests. Negative: `output` is not among them,
    // ESP32 GPIO1 belongs to emu#090.
    // TC-090-2: GPIO1 and GPIO3 run since emu#090 (were gap emu#090).
    for chip in ["esp32", "esp32s3"] {
        let cells = plan(&builtin(chip));
        let drains: Vec<&Cell> = cells
            .iter()
            .filter(|c| c.function == Function::OpenDrain)
            .collect();
        assert!(!drains.is_empty(), "{chip}");
        for cell in &drains {
            let console = chip == "esp32" && [1, 3].contains(&cell.gpio);
            assert_eq!(
                fixed(chip, cell.gpio, cell.function).is_some_and(|t| t.starts_with("emu#087")),
                !console,
                "{chip}: GPIO{}",
                cell.gpio
            );
            assert_eq!(
                cell.status,
                Status::Run,
                "{chip}: GPIO{} open-drain",
                cell.gpio
            );
        }
    }
    assert_eq!(fixed("esp32", 4, Function::Output), None);
    assert!(fixed("esp32", 1, Function::OpenDrain).is_some_and(|t| t.starts_with("emu#090")));
    assert_eq!(gap("esp32", 1, Function::OpenDrain), None);
}

/// emu#088: SDA at each rising SCL edge between the start and the stop
/// condition (the rise of the stop itself left out), and the times of the rising SCL edges. Levels start at
/// 0 (fresh session).
pub fn i2c_wire(scl: &[(u64, u8)], sda: &[(u64, u8)]) -> Result<(Vec<u8>, Vec<u64>), String> {
    let mut events: Vec<(u64, bool, u8)> = scl.iter().map(|&(t, l)| (t, true, l)).collect();
    events.extend(sda.iter().map(|&(t, l)| (t, false, l)));
    events.sort_by_key(|e| e.0);
    let (mut c, mut d) = (0u8, 0u8);
    let (mut started, mut stopped) = (false, false);
    let (mut bits, mut rises) = (Vec::new(), Vec::new());
    for (t, is_scl, level) in events {
        if is_scl {
            if started && c == 0 && level == 1 {
                bits.push(d);
                rises.push(t);
            }
            c = level;
        } else {
            if c == 1 && d == 1 && level == 0 && !started {
                started = true;
            } else if c == 1 && d == 0 && level == 1 && started {
                // The SCL rise of the stop condition carries no bit.
                bits.pop();
                rises.pop();
                stopped = true;
                break;
            }
            d = level;
        }
    }
    if !started {
        return Err("no start condition (SDA falls while SCL is high)".to_string());
    }
    if !stopped {
        return Err(format!("no stop condition after the bits {bits:?}"));
    }
    Ok((bits, rises))
}

#[test]
fn an_i2c_wire_without_start_or_stop_is_refused() {
    // emu#088, the decoder of the I2C tests (negative): SCL clocks without a
    // start, and a start without a stop, are found.
    let scl = [(0, 1), (10, 0), (20, 1), (30, 0)];
    assert_eq!(
        i2c_wire(&scl, &[(0, 1)]),
        Err("no start condition (SDA falls while SCL is high)".to_string())
    );
    assert_eq!(
        i2c_wire(&scl, &[(0, 1), (5, 0)]),
        Err("no stop condition after the bits [0]".to_string())
    );
    let scl = [(0, 1), (10, 0), (20, 1), (30, 0), (40, 1)];
    assert_eq!(
        i2c_wire(&scl, &[(0, 1), (5, 0), (15, 1), (35, 0), (45, 1)]),
        Ok((vec![1], vec![20]))
    );
}

#[test]
fn the_i2c_cells_of_088_run() {
    // emu#088 R2: no `i2c` cell is a gap; the cells of its gap test run in
    // the every-cell tests. Negative: `output` is not among them, ESP32
    // GPIO1 belongs to emu#090.
    // TC-090-2: GPIO1 and GPIO3 run since emu#090 (were gap emu#090); the
    // negative cell `uart-tx` of TC-089-2 is closed by emu#090, so `output`
    // (never a gap) takes its place.
    for chip in ["esp32", "esp32s3"] {
        let cells = plan(&builtin(chip));
        let i2c: Vec<&Cell> = cells
            .iter()
            .filter(|c| c.function == Function::I2c)
            .collect();
        assert!(!i2c.is_empty(), "{chip}");
        for cell in &i2c {
            let console = chip == "esp32" && [1, 3].contains(&cell.gpio);
            assert_eq!(
                fixed(chip, cell.gpio, cell.function).is_some_and(|t| t.starts_with("emu#088")),
                !console,
                "{chip}: GPIO{}",
                cell.gpio
            );
            assert_eq!(cell.status, Status::Run, "{chip}: GPIO{} i2c", cell.gpio);
        }
    }
    assert_eq!(fixed("esp32", 4, Function::Output), None);
    assert_eq!(gap("esp32", 4, Function::Output), None);
    assert!(fixed("esp32", 1, Function::I2c).is_some_and(|t| t.starts_with("emu#090")));
    assert_eq!(gap("esp32", 1, Function::I2c), None);
}

#[test]
fn the_spi_cells_of_089_run() {
    // emu#089 R3: no `spi-out` or `spi-in` cell is a gap; the cells of its
    // gap test run in the every-cell tests. Negative: ESP32 GPIO1 belongs to
    // emu#090, `output` is not among the cells of emu#089.
    // TC-090-2: GPIO1 and GPIO3 run since emu#090 (were gap emu#090).
    for chip in ["esp32", "esp32s3"] {
        let cells = plan(&builtin(chip));
        let spi: Vec<&Cell> = cells
            .iter()
            .filter(|c| matches!(c.function, Function::SpiOut | Function::SpiIn))
            .collect();
        assert!(!spi.is_empty(), "{chip}");
        for cell in &spi {
            let console = chip == "esp32" && [1, 3].contains(&cell.gpio);
            assert_eq!(cell.status, Status::Run, "{chip}: GPIO{}", cell.gpio);
            let of_089 =
                fixed(chip, cell.gpio, cell.function).is_some_and(|t| t.starts_with("emu#089"));
            assert_eq!(of_089, !console, "{chip}: GPIO{}", cell.gpio);
        }
    }
    assert_eq!(fixed("esp32s3", 4, Function::Output), None);
    assert!(fixed("esp32", 1, Function::SpiOut).is_some_and(|t| t.starts_with("emu#090")));
    assert_eq!(gap("esp32", 1, Function::SpiOut), None);
}

/// emu#089: MOSI at each rising SCLK edge (mode 0) and the times of the
/// rising edges. Levels start at 0 (fresh session); SCLK must end low.
pub fn spi_wire(sclk: &[(u64, u8)], mosi: &[(u64, u8)]) -> Result<(Vec<u8>, Vec<u64>), String> {
    let level_at = |t: u64| {
        mosi.iter()
            .take_while(|&&(at, _)| at <= t)
            .last()
            .map_or(0, |&(_, level)| level)
    };
    let mut c = 0u8;
    let (mut bits, mut rises) = (Vec::new(), Vec::new());
    for &(t, level) in sclk {
        if c == 0 && level == 1 {
            bits.push(level_at(t));
            rises.push(t);
        }
        c = level;
    }
    if rises.is_empty() {
        return Err("no rising SCLK edge".to_string());
    }
    if c != 0 {
        return Err(format!("SCLK ends high after {} rising edges", rises.len()));
    }
    Ok((bits, rises))
}

#[test]
fn an_spi_wire_that_ends_high_is_refused() {
    // emu#089, the decoder of the SPI tests (negative): no clock, and a clock
    // that stays high, are found; MOSI is read at the rising edge.
    assert_eq!(
        spi_wire(&[], &[(0, 1)]),
        Err("no rising SCLK edge".to_string())
    );
    assert_eq!(
        spi_wire(&[(10, 1), (20, 0), (30, 1)], &[]),
        Err("SCLK ends high after 2 rising edges".to_string())
    );
    let mosi = [(5, 1), (25, 0)];
    assert_eq!(
        spi_wire(&[(10, 1), (20, 0), (30, 1), (40, 0)], &mosi),
        Ok((vec![1, 0], vec![10, 30]))
    );
}

#[test]
fn an_extra_cell_is_not_skipped() {
    // C6 (R3, negative): one more function in a copy of the matrix gives one
    // more cell, counted as run.
    let mut matrix = builtin("esp32");
    let before = counts(&plan(&matrix));
    let gpio = matrix.gpios.iter_mut().find(|g| g.gpio == 5).unwrap();
    gpio.functions.retain(|f| *f != Function::Pwm);
    let without = counts(&plan(&matrix));
    let gpio = matrix.gpios.iter_mut().find(|g| g.gpio == 5).unwrap();
    gpio.functions.push(Function::Pwm);
    let after = counts(&plan(&matrix));
    assert_eq!(without.0 + 1, before.0);
    assert_eq!(after, before);
    assert_eq!(without.1 + 1, after.1);
}

#[test]
fn the_seed_fixes_the_sequence() {
    // C7, C8 (R4): same seed, same order; another seed, another order.
    let cells: Vec<Cell> = plan(&builtin("esp32s3"))
        .into_iter()
        .filter(|c| c.status == Status::Run)
        .collect();
    let a = shuffled(&cells, 7, 40);
    assert_eq!(a, shuffled(&cells, 7, 40));
    assert_eq!(a.len(), 40);
    assert_ne!(a, shuffled(&cells, 8, 40));
    assert_ne!(a, cells[..40].to_vec());
}

/// Sessions of `serve` with the matrix firmware: the host side of R2.
pub mod run {
    use std::cell::RefCell;
    use std::collections::{HashMap, HashSet, VecDeque};
    use std::process::Child;
    use std::time::{Duration, Instant};

    use super::{Cell, Chip, Results, Status, builtin, counts, fixed, plan, shuffled};
    use crate::client::Client;
    use crate::common::{finish, read_listening, spawn_in};
    use lohuwika_emu_bridge::matrix::{Function, Matrix};
    use lohuwika_emu_bridge::protocol::{Encoding, Message, Uart};

    const MS: u64 = 1_000_000_000;
    const BAUD: u64 = 115_200;
    /// One UART byte (8N1) at 115200 baud.
    const BYTE: u64 = 10 * 1_000_000_000_000 / BAUD;
    /// Horizon of one `advance` while waiting for an answer.
    const STEP: u64 = MS;
    /// R2 edge case: wall time per cell.
    const CELL_LIMIT: Duration = Duration::from_secs(2);
    /// Boot up to the ready line, wall time.
    const BOOT_LIMIT: Duration = Duration::from_secs(60);
    /// Boot up to the ready line, virtual time (the boot takes about 50 ms).
    const BOOT_VIRTUAL: u64 = 1_000 * MS;

    /// Which cells a run takes.
    pub enum Mode {
        /// Every cell with status `Run` (R3).
        Plan,
        /// The cells of one gap ticket (`emu#NNN`), R5.
        Gap(&'static str),
        /// `count` cells with status `Run` in the order of `seed` (R4).
        Random(u64, usize),
    }

    /// Pin mode of a session: one mode per pin, so a function runs in the
    /// session of its direction.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Kind {
        Out,
        In,
        Adc,
        /// emu#074.
        Dac,
        Touch,
    }

    /// Kinds in which `function` has a check.
    fn kinds(function: Function) -> &'static [Kind] {
        match function {
            Function::Output
            | Function::Pwm
            | Function::UartTx
            | Function::I2c
            | Function::SpiOut
            | Function::InputOnly => &[Kind::Out],
            Function::OpenDrain => &[Kind::Out, Kind::In],
            Function::Input
            | Function::PullUp
            | Function::PullDown
            | Function::UartRx
            | Function::SpiIn => &[Kind::In],
            Function::Adc => &[Kind::Adc],
            Function::Dac => &[Kind::Dac],
            Function::Touch => &[Kind::Touch],
            _ => &[],
        }
    }

    pub fn name(gpio: u32) -> String {
        format!("GPIO{gpio}")
    }

    /// Answer line of the firmware with the times around it.
    pub struct Reply {
        pub text: String,
        /// End of the command's last byte.
        pub sent: u64,
        /// Start of the answer's first byte.
        pub answered: u64,
        /// Output events on other pins than the console from `sent` on.
        pub events: Vec<Message>,
    }

    impl Reply {
        /// Edges `(t, level)` on `gpio` between command and answer.
        pub fn edges(&self, gpio: u32) -> Vec<(u64, u8)> {
            let pin = name(gpio);
            self.events
                .iter()
                .filter_map(|m| match m {
                    Message::Edge { t, pin: p, level } if *p == pin => Some((*t, *level)),
                    _ => None,
                })
                .collect()
        }
    }

    pub struct Bench<'a> {
        pub chip: &'a Chip,
        pub kind: Kind,
        client: Client,
        child: Option<Child>,
        /// Console pins of the commands.
        tx: String,
        rx: String,
        /// Console bytes not yet in a line, with their start times.
        pending: Vec<(u64, u8)>,
        /// Output events since the last command.
        events: Vec<Message>,
        /// Last level the endpoint reported per pin (0 at the start).
        pub level: HashMap<String, u8>,
        /// Pins the host has driven (no longer open).
        pub driven: HashSet<u32>,
        /// Voltages for the next `sample` requests.
        volts: RefCell<VecDeque<f64>>,
        deadline: Instant,
        /// Virtual time limit up to the ready line.
        boot_until: Option<u64>,
        /// Why the session cannot go on.
        broken: Option<String>,
        pub ready: String,
    }

    impl<'a> Bench<'a> {
        /// `serve` with the matrix firmware; `console`: UART0 moved to the
        /// alternative pins, so the console pins can be tested.
        pub fn open(chip: &'a Chip, matrix: &Matrix, kind: Kind, console: bool) -> Self {
            let firmware = format!("downloads/examples/{}/matrix.bin", chip.id);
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
                panic!("{}: serve did not start (exit {code:?}): {stderr}", chip.id);
            };
            let mut client = Client::connect(&spec, Encoding::Json);
            client.hello_with(&["dac", "pwm", "sample", "touch", "uart"]);
            client.no_drain();
            let (tx, rx) = if console { chip.alt } else { chip.console };
            let mut pins: Vec<(String, &str)> = vec![(name(tx), "out"), (name(rx), "in")];
            let partners = [chip.partners.0, chip.partners.1];
            for g in &matrix.gpios {
                let gpio = g.gpio;
                if gpio == tx || gpio == rx || (console && gpio == chip.select) {
                    continue;
                }
                let tested = !console || gpio == chip.console.0 || gpio == chip.console.1;
                let mode = match kind {
                    _ if !tested && partners.contains(&gpio) => "out",
                    _ if !tested => continue,
                    Kind::Out if g.has(Function::Output) => "out",
                    Kind::Out | Kind::In => "in",
                    Kind::Adc if g.has(Function::Adc) => "adc",
                    Kind::Dac if g.has(Function::Dac) => "dac",
                    Kind::Touch if g.has(Function::Touch) => "touch",
                    Kind::Adc | Kind::Dac | Kind::Touch => continue,
                };
                pins.push((name(gpio), mode));
            }
            if console {
                pins.push((name(chip.select), "in"));
            }
            let list: Vec<(&str, &str)> = pins.iter().map(|(p, m)| (p.as_str(), *m)).collect();
            client.pinmap_modes(chip.id, &list);
            if console {
                client.send(&Message::Edge {
                    t: 0,
                    pin: name(chip.select),
                    level: 1,
                });
            }
            let mut bench = Bench {
                chip,
                kind,
                client,
                child: Some(child),
                tx: name(tx),
                rx: name(rx),
                pending: Vec::new(),
                events: Vec::new(),
                level: HashMap::new(),
                driven: HashSet::new(),
                volts: RefCell::new(VecDeque::new()),
                deadline: Instant::now() + BOOT_LIMIT,
                boot_until: Some(BOOT_VIRTUAL),
                broken: None,
                ready: String::new(),
            };
            let want = if console { "moved" } else { "default" };
            let ready = loop {
                match bench.read_line() {
                    Ok((line, _)) if line.starts_with("matrix ready") => break line,
                    Ok(_) => {}
                    Err(e) => break format!("no ready line: {e}"),
                }
            };
            if ready != format!("matrix ready {} {want}", chip.id) {
                bench.broken = Some(format!("{kind:?} session: {ready}"));
            }
            bench.ready = ready;
            bench.boot_until = None;
            bench.events.clear();
            bench
        }

        /// Starts the 2 s limit of a cell.
        pub fn start_cell(&mut self) {
            self.deadline = Instant::now() + CELL_LIMIT;
        }

        fn advance(&mut self) -> Result<(), String> {
            if Instant::now() > self.deadline {
                return Err("no answer within the time limit".to_string());
            }
            if let Some(limit) = self.boot_until
                && self.client.accepted_time() >= limit
            {
                return Err(format!("nothing within {limit} ps"));
            }
            let until = self.client.accepted_time() + STEP;
            let volts = &self.volts;
            let answer = |_: &str| volts.borrow_mut().pop_front().unwrap_or(0.0);
            let messages = self.client.advance_answering(until, &answer)?;
            for message in messages {
                match message {
                    Message::Uart(Uart {
                        t, pin, baud, data, ..
                    }) if pin == self.tx => {
                        let frame = 10 * 1_000_000_000_000 / baud.max(1);
                        for (i, byte) in data.into_iter().enumerate() {
                            self.pending.push((t + i as u64 * frame, byte));
                        }
                    }
                    Message::Stopped { .. } | Message::Sample { .. } => {}
                    other => {
                        if let Message::Edge { pin, level, .. } = &other {
                            self.level.insert(pin.clone(), *level);
                        }
                        self.events.push(other);
                    }
                }
            }
            Ok(())
        }

        /// Next console line (without `\r`) and the time of its first byte.
        fn read_line(&mut self) -> Result<(String, u64), String> {
            loop {
                if let Some(end) = self.pending.iter().position(|(_, b)| *b == b'\n') {
                    let line: Vec<(u64, u8)> = self.pending.drain(..=end).collect();
                    let t = line[0].0;
                    let text: String = line
                        .iter()
                        .filter(|(_, b)| *b != b'\r' && *b != b'\n')
                        .map(|(_, b)| char::from(*b))
                        .collect();
                    return Ok((text, t));
                }
                self.advance()?;
            }
        }

        fn send_uart(&mut self, pin: &str, data: &[u8]) -> u64 {
            let t = self.client.accepted_time();
            self.client.send(&Message::Uart(Uart {
                t,
                pin: pin.to_string(),
                baud: BAUD,
                format: "8N1".to_string(),
                data: data.to_vec(),
            }));
            t + data.len() as u64 * BYTE
        }

        /// Sends `line` and waits for the answer line.
        pub fn command(&mut self, line: &str) -> Result<Reply, String> {
            if let Some(why) = &self.broken {
                return Err(format!("session broken: {why}"));
            }
            self.events.clear();
            let rx = self.rx.clone();
            let sent = self.send_uart(&rx, format!("{line}\n").as_bytes());
            match self.read_line() {
                Ok((text, answered)) => Ok(Reply {
                    text,
                    sent,
                    answered,
                    events: std::mem::take(&mut self.events),
                }),
                Err(e) => {
                    let why = format!("'{line}': {e}");
                    self.broken = Some(why.clone());
                    Err(why)
                }
            }
        }

        /// Like [`Bench::command`]; the answer must be exactly `want`.
        pub fn expect(&mut self, line: &str, want: &str) -> Result<Reply, String> {
            let reply = self.command(line)?;
            if reply.text == want {
                Ok(reply)
            } else {
                Err(format!(
                    "'{line}': answer '{}', expected '{want}'",
                    reply.text
                ))
            }
        }

        /// Next answer line after `command` (two-line commands).
        pub fn next_line(&mut self) -> Result<Reply, String> {
            self.events.clear();
            let sent = self.client.accepted_time();
            let (text, answered) = self.read_line().inspect_err(|e| {
                self.broken = Some(e.clone());
            })?;
            Ok(Reply {
                text,
                sent,
                answered,
                events: std::mem::take(&mut self.events),
            })
        }

        /// Host drives `gpio` to `level` now.
        pub fn drive(&mut self, gpio: u32, level: u8) {
            let t = self.client.accepted_time();
            self.client.send(&Message::Edge {
                t,
                pin: name(gpio),
                level,
            });
            self.driven.insert(gpio);
        }

        /// Bytes from the host on `gpio` now.
        pub fn send_bytes(&mut self, gpio: u32, data: &[u8]) {
            self.send_uart(&name(gpio), data);
        }

        pub fn queue_volts(&self, volts: &[f64]) {
            self.volts.borrow_mut().extend(volts);
        }

        /// Ends the session; returns stderr of `serve`.
        pub fn close(mut self) -> String {
            let Some(child) = self.child.take() else {
                return String::new();
            };
            if self.broken.is_none() {
                self.client.bye();
            } else {
                drop(self.client);
            }
            let (_, _, stderr) = finish(child);
            stderr
        }
    }

    /// `gpio` at `level` after `reply`, with an edge inside the window when
    /// the level changed.
    fn level_after(
        bench: &Bench,
        reply: &Reply,
        gpio: u32,
        before: u8,
        level: u8,
    ) -> Result<(), String> {
        let edges = reply.edges(gpio);
        let now = bench.level.get(&name(gpio)).copied().unwrap_or(0);
        if now != level {
            return Err(format!(
                "level {now} after the command, expected {level}: {edges:?}"
            ));
        }
        if before != level && edges.is_empty() {
            return Err(format!("no edge to {level}"));
        }
        for (t, _) in &edges {
            if *t < reply.sent || *t > reply.answered {
                return Err(format!(
                    "edge at {t} ps outside command end {} ps and answer {} ps",
                    reply.sent, reply.answered
                ));
            }
        }
        Ok(())
    }

    /// Output levels 0, 1, 0 with `function` (`output` or `open-drain`).
    fn levels(bench: &mut Bench, gpio: u32, function: &str) -> Result<(), String> {
        for level in [0u8, 1, 0] {
            let before = bench.level.get(&name(gpio)).copied().unwrap_or(0);
            let line = format!("{gpio} {function} {level}");
            let reply = bench.command(&line)?;
            if !reply.text.starts_with("ok") {
                return Err(format!("'{line}': answer '{}'", reply.text));
            }
            level_after(bench, &reply, gpio, before, level)
                .map_err(|e| format!("'{line}': {e}"))?;
        }
        Ok(())
    }

    /// Reads `gpio` with `function` while the host drives `level`.
    fn read(bench: &mut Bench, gpio: u32, function: &str, level: u8) -> Result<(), String> {
        bench.drive(gpio, level);
        bench
            .expect(&format!("{gpio} {function}"), &format!("ok {level}"))
            .map(|_| ())
            .map_err(|e| format!("host drives {level}: {e}"))
    }

    fn pwm(bench: &mut Bench, gpio: u32) -> Result<(), String> {
        for (hz, percent) in [(1000u64, 25u64), (4000, 60)] {
            let line = format!("{gpio} pwm {hz} {percent}");
            let reply = bench.expect(&line, "ok")?;
            let pin = name(gpio);
            let last = reply.events.iter().rev().find_map(|m| match m {
                Message::Pwm(p) if p.pin == pin => Some(p.clone()),
                _ => None,
            });
            let Some(p) = last else {
                return Err(format!("'{line}': no pwm message: {:?}", reply.events));
            };
            let period = 1_000_000_000_000 / hz;
            let high = period * percent / 100;
            // R2: within 1 % of the period.
            let tolerance = period / 100;
            if p.period_ps.abs_diff(period) > tolerance || p.high_ps.abs_diff(high) > tolerance {
                return Err(format!(
                    "'{line}': period {} ps, high {} ps; expected {period} ps, {high} ps (1 %)",
                    p.period_ps, p.high_ps
                ));
            }
        }
        Ok(())
    }

    /// Bytes as lowercase hex, two digits each.
    fn hex(data: &[u8]) -> String {
        data.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn uart_tx(bench: &mut Bench, gpio: u32) -> Result<(), String> {
        let data = [0x55, gpio as u8, 0xa5];
        let line = format!("{gpio} uart-tx {}", hex(&data));
        let reply = bench.expect(&line, "ok")?;
        let pin = name(gpio);
        let got: Vec<u8> = reply
            .events
            .iter()
            .filter_map(|m| match m {
                Message::Uart(u) if u.pin == pin && u.baud.abs_diff(BAUD) <= BAUD / 100 => {
                    Some(u.data.clone())
                }
                _ => None,
            })
            .flatten()
            .collect();
        if got != data {
            return Err(format!(
                "'{line}': bytes {got:02x?} on {pin}: {:?}",
                reply.events
            ));
        }
        Ok(())
    }

    fn uart_rx(bench: &mut Bench, gpio: u32) -> Result<(), String> {
        let data = [0x5a, gpio as u8, 0xc3];
        let line = format!("{gpio} uart-rx {}", data.len());
        bench.expect(&line, "ok")?;
        bench.send_bytes(gpio, &data);
        bench.driven.insert(gpio);
        let want = format!("rx {}", hex(&data));
        let reply = bench.next_line()?;
        if reply.text != want {
            return Err(format!(
                "'{line}': answer '{}', expected '{want}'",
                reply.text
            ));
        }
        Ok(())
    }

    /// I2C SCL or SPI SCLK on `gpio`: at least `clocks` clock pulses.
    fn clocked(bench: &mut Bench, gpio: u32, function: &str, clocks: usize) -> Result<(), String> {
        let line = format!("{gpio} {function}");
        let reply = bench.command(&line)?;
        if !reply.text.starts_with("ok") {
            return Err(format!("'{line}': answer '{}'", reply.text));
        }
        let edges = reply.edges(gpio);
        if edges.len() < 2 * clocks {
            return Err(format!(
                "'{line}': {} edges on GPIO{gpio}, expected at least {}",
                edges.len(),
                2 * clocks
            ));
        }
        Ok(())
    }

    fn spi_in(bench: &mut Bench, gpio: u32) -> Result<(), String> {
        for (level, byte) in [(1u8, "ff"), (0, "00")] {
            bench.drive(gpio, level);
            bench
                .expect(&format!("{gpio} spi-in"), &format!("ok {byte}"))
                .map_err(|e| format!("host drives {level}: {e}"))?;
        }
        Ok(())
    }

    /// R2 ADC: two voltages inside the range of each attenuation give
    /// rising codes inside (0, 4095); 3 V at 0 dB is full scale.
    fn adc(bench: &mut Bench, matrix: &Matrix, gpio: u32) -> Result<(), String> {
        let mut volts = Vec::new();
        for atten in &matrix.adc.atten {
            let (lo, hi) = (f64::from(atten.min_mv), f64::from(atten.max_mv));
            volts.push((lo + (hi - lo) / 4.0) / 1000.0);
            volts.push((lo + 3.0 * (hi - lo) / 4.0) / 1000.0);
        }
        volts.push(3.0);
        bench.queue_volts(&volts);
        let line = format!("{gpio} adc");
        let reply = bench.command(&line)?;
        let codes: Vec<i64> = reply
            .text
            .strip_prefix("ok ")
            .map(|rest| rest.split(' ').filter_map(|w| w.parse().ok()).collect())
            .unwrap_or_default();
        if codes.len() != volts.len() {
            return Err(format!("'{line}': answer '{}'", reply.text));
        }
        for (a, pair) in codes[..8].chunks(2).enumerate() {
            if !(0 < pair[0] && pair[0] < pair[1] && pair[1] < 4095) {
                return Err(format!(
                    "attenuation {a}: codes {pair:?} for {:?} V, expected rising inside (0, 4095)",
                    &volts[2 * a..2 * a + 2]
                ));
            }
        }
        if codes[8] != 4095 {
            return Err(format!(
                "3 V at attenuation 0: code {}, expected 4095",
                codes[8]
            ));
        }
        Ok(())
    }

    /// emu#074 C1, C2: code 128 of 255 of 3.3 V, full scale, then off. Each
    /// change comes between the command's end and the answer.
    fn dac(bench: &mut Bench, gpio: u32) -> Result<(), String> {
        let steps = [
            ("128", Some(3.3 * 128.0 / 255.0)),
            ("255", Some(3.3)),
            ("off", None),
        ];
        for (code, want) in steps {
            let line = format!("{gpio} dac {code}");
            let reply = bench.expect(&line, "ok")?;
            let last = reply.events.iter().rev().find_map(|m| match m {
                Message::Analog { t, pin, volts } if *pin == name(gpio) => Some((*t, *volts)),
                _ => None,
            });
            let Some((t, volts)) = last else {
                return Err(format!("'{line}': no analog message: {:?}", reply.events));
            };
            let same = match (volts, want) {
                (Some(volts), Some(want)) => (volts - want).abs() < 1e-6,
                (volts, want) => volts == want,
            };
            if !same || t < reply.sent || t > reply.answered {
                return Err(format!(
                    "'{line}': {volts:?} V at {t} ps, expected {want:?}"
                ));
            }
        }
        Ok(())
    }

    /// Answer of `touch` (one scan, scan timer, benchmark, past the
    /// threshold) for a pad that is untouched or touched.
    pub fn touch_answer(chip: &Chip, touched: bool) -> &'static str {
        match (chip.id, touched) {
            ("esp32", false) => "ok 1000 1000 0 0",
            ("esp32", true) => "ok 400 400 0 1",
            (_, false) => "ok 30000 30000 30000 0",
            (_, true) => "ok 45000 45000 30000 1",
        }
    }

    /// emu#074 C3, C4: no value yet, touched, released.
    fn touch(bench: &mut Bench, gpio: u32) -> Result<(), String> {
        for level in [None, Some(1), Some(0)] {
            if let Some(level) = level {
                bench.drive(gpio, level);
            }
            let want = touch_answer(bench.chip, level == Some(1));
            bench
                .expect(&format!("{gpio} touch"), want)
                .map_err(|e| format!("host gives {level:?}: {e}"))?;
        }
        Ok(())
    }

    /// The part of `cell` in the session of `bench.kind`, then `reset`.
    fn check(bench: &mut Bench, matrix: &Matrix, cell: &Cell) -> Result<(), String> {
        let g = cell.gpio;
        let result = match (bench.kind, cell.function) {
            (Kind::Out, Function::Output) => levels(bench, g, "output"),
            (Kind::Out, Function::OpenDrain) => levels(bench, g, "open-drain"),
            (Kind::Out, Function::Pwm) => pwm(bench, g),
            (Kind::Out, Function::UartTx) => uart_tx(bench, g),
            (Kind::Out, Function::I2c) => clocked(bench, g, "i2c", 9),
            (Kind::Out, Function::SpiOut) => clocked(bench, g, "spi-out", 8),
            (Kind::Out, Function::InputOnly) => bench
                .expect(&format!("{g} output 1"), "err not-allowed")
                .and_then(|_| bench.expect(&format!("{g} pwm 1000 50"), "err not-allowed"))
                .map(|_| ()),
            (Kind::In, Function::Input) => {
                read(bench, g, "input", 1).and_then(|()| read(bench, g, "input", 0))
            }
            (Kind::In, Function::PullUp) => read(bench, g, "pull-up", 0),
            (Kind::In, Function::PullDown) => read(bench, g, "pull-down", 1),
            (Kind::In, Function::OpenDrain) => {
                // Released high: the host's level wins (wired AND).
                read(bench, g, "open-drain 1", 0).and_then(|()| read(bench, g, "open-drain 1", 1))
            }
            (Kind::In, Function::UartRx) => uart_rx(bench, g),
            (Kind::In, Function::SpiIn) => spi_in(bench, g),
            (Kind::Adc, Function::Adc) => adc(bench, matrix, g),
            (Kind::Dac, Function::Dac) => dac(bench, g),
            (Kind::Touch, Function::Touch) => touch(bench, g),
            _ => return Ok(()),
        };
        let reset = bench.expect(&format!("{g} reset"), "ok").map(|_| ());
        result.and(reset)
    }

    /// Pull resistors with the pin open (no host level yet): pull-up reads
    /// 1, then pull-down reads 0.
    fn pulls_open(bench: &mut Bench, gpio: u32, up: bool, down: bool) -> [Result<(), String>; 2] {
        let mut one = |function: &str, want: u8, on: bool| {
            if !on {
                return Ok(());
            }
            bench
                .expect(&format!("{gpio} {function}"), &format!("ok {want}"))
                .map(|_| ())
                .map_err(|e| format!("pin open: {e}"))
        };
        let a = one("pull-up", 1, up);
        let b = one("pull-down", 0, down);
        let reset = bench.expect(&format!("{gpio} reset"), "ok").map(|_| ());
        [a.and(reset.clone()), b.and(reset)]
    }

    fn record(results: &mut Results, cell: &Cell, chip: &str, result: Result<(), String>) {
        let entry = results
            .entry((cell.gpio, cell.function.as_str()))
            .or_default();
        if let Err(e) = result {
            entry.push(format!("{chip}: GPIO{} {}: {e}", cell.gpio, cell.function));
        }
    }

    /// Runs `cells` in one session of `kind`.
    fn session(
        chip: &Chip,
        matrix: &Matrix,
        kind: Kind,
        console: bool,
        cells: &[Cell],
        results: &mut Results,
        extra: &dyn Fn(&mut Bench) -> Vec<String>,
    ) -> Vec<String> {
        let todo: Vec<&Cell> = cells
            .iter()
            .filter(|c| kinds(c.function).contains(&kind))
            .collect();
        if todo.is_empty() {
            return Vec::new();
        }
        let mut bench = Bench::open(chip, matrix, kind, console);
        if kind == Kind::In {
            let pins: Vec<u32> = todo
                .iter()
                .filter(|c| matches!(c.function, Function::PullUp | Function::PullDown))
                .map(|c| c.gpio)
                .collect();
            let mut done = HashSet::new();
            for gpio in pins {
                if !done.insert(gpio) || bench.driven.contains(&gpio) {
                    continue;
                }
                let has = |f| todo.iter().any(|c| c.gpio == gpio && c.function == f);
                let (up, down) = (has(Function::PullUp), has(Function::PullDown));
                bench.start_cell();
                let [a, b] = pulls_open(&mut bench, gpio, up, down);
                for (on, f, r) in [(up, Function::PullUp, a), (down, Function::PullDown, b)] {
                    if on {
                        let cell = Cell {
                            gpio,
                            function: f,
                            status: Status::Run,
                        };
                        record(results, &cell, chip.id, r);
                    }
                }
            }
        }
        for cell in todo {
            bench.start_cell();
            let result = check(&mut bench, matrix, cell);
            record(results, cell, chip.id, result);
        }
        bench.start_cell();
        let mut problems = extra(&mut bench);
        let stderr = bench.close();
        if !stderr.is_empty() {
            eprintln!(
                "{}: {kind:?} session (console {console}): stderr:\n{stderr}",
                chip.id
            );
        }
        problems.retain(|p| !p.is_empty());
        problems
    }

    /// Edge cases of R1 in the `out` session: a function the pin lacks is
    /// `err not-allowed` and leaves the level; a missing pad is `err no-pin`.
    fn edge_cases<'m>(chip: &Chip, matrix: &'m Matrix) -> impl Fn(&mut Bench) -> Vec<String> + 'm {
        let no_adc = matrix
            .gpios
            .iter()
            .find(|g| {
                g.has(Function::Output)
                    && !g.has(Function::Adc)
                    && g.gpio != chip.console.0
                    && g.gpio != chip.console.1
            })
            .map(|g| g.gpio);
        let missing = chip.missing;
        move |bench: &mut Bench| {
            let mut problems = Vec::new();
            let id = bench.chip.id;
            if let Some(g) = no_adc {
                // C2: level 1 first, then `adc`: refused, no edge.
                let result = bench.expect(&format!("{g} output 1"), "ok").and_then(|_| {
                    let reply = bench.expect(&format!("{g} adc"), "err not-allowed")?;
                    let edges = reply.edges(g);
                    let level = bench.level.get(&name(g)).copied();
                    if !edges.is_empty() || level != Some(1) {
                        return Err(format!("level changed: {edges:?}, now {level:?}"));
                    }
                    Ok(())
                });
                if let Err(e) = result {
                    problems.push(format!("{id}: GPIO{g} adc not allowed: {e}"));
                }
            }
            for gpio in missing {
                // C12: a pad the chip lacks.
                if let Err(e) = bench.expect(&format!("{gpio} output 1"), "err no-pin") {
                    problems.push(format!("{id}: GPIO{gpio}: {e}"));
                }
            }
            problems
        }
    }

    /// Runs the cells of `mode` on `chip`, prints the count line and fails
    /// with every failing cell (chip, pin, function).
    pub fn run_chip(chip: &Chip, mode: Mode) -> Results {
        let matrix = builtin(chip.id);
        let all = plan(&matrix);
        let cells: Vec<Cell> = match mode {
            Mode::Plan => all
                .iter()
                .filter(|c| c.status == Status::Run)
                .cloned()
                .collect(),
            Mode::Gap(ticket) => {
                let of = |c: &Cell| match c.status {
                    Status::Gap(t) => Some(t),
                    Status::Run => fixed(chip.id, c.gpio, c.function),
                    Status::NotRun(_) => None,
                };
                let cells: Vec<Cell> = all
                    .iter()
                    .filter(|c| of(c).is_some_and(|t| t.starts_with(ticket)))
                    .cloned()
                    .collect();
                assert!(!cells.is_empty(), "{}: no cell of {ticket}", chip.id);
                cells
            }
            Mode::Random(seed, count) => {
                let run: Vec<Cell> = all
                    .iter()
                    .filter(|c| {
                        c.status == Status::Run
                            && c.gpio != chip.console.0
                            && c.gpio != chip.console.1
                    })
                    .cloned()
                    .collect();
                let order = shuffled(&run, seed, count);
                let list: Vec<String> = order
                    .iter()
                    .map(|c| format!("{} {}", c.gpio, c.function))
                    .collect();
                println!("matrix: {}: seed {seed}: {}", chip.id, list.join(", "));
                order
            }
        };
        let (console, normal): (Vec<Cell>, Vec<Cell>) = cells
            .iter()
            .cloned()
            .partition(|c| c.gpio == chip.console.0 || c.gpio == chip.console.1);
        let mut results = Results::new();
        let mut problems = Vec::new();
        let none = |_: &mut Bench| Vec::new();
        let edges = edge_cases(chip, &matrix);
        let plan_mode = matches!(mode, Mode::Plan);
        for kind in [Kind::Out, Kind::In, Kind::Adc, Kind::Dac, Kind::Touch] {
            let extra: &dyn Fn(&mut Bench) -> Vec<String> = if kind == Kind::Out && plan_mode {
                &edges
            } else {
                &none
            };
            problems.extend(session(
                chip,
                &matrix,
                kind,
                false,
                &normal,
                &mut results,
                extra,
            ));
            problems.extend(session(
                chip,
                &matrix,
                kind,
                true,
                &console,
                &mut results,
                &none,
            ));
        }
        let failed: Vec<&String> = results.values().flatten().collect();
        let pass = results.values().filter(|v| v.is_empty()).count();
        if plan_mode {
            let (n, _, ignored, not_run) = counts(&all);
            println!(
                "matrix: {}: {n} cells, {pass} pass, {ignored} ignored, {not_run} not run",
                chip.id
            );
        }
        for line in &failed {
            println!("{line}");
        }
        for line in &problems {
            println!("{line}");
        }
        assert!(
            failed.is_empty() && problems.is_empty(),
            "{}: {} failures, {} edge case problems (lines above)",
            chip.id,
            failed.len(),
            problems.len()
        );
        assert_eq!(
            results.len(),
            cells.len(),
            "{}: every cell has a result",
            chip.id
        );
        results
    }
}

/// Times (release, median of 3, 2026-12-25): every cell 15 s (`esp32`) and
/// 20 s (`esp32s3`), random sequence 5 s, today's behaviour 3 to 5 s.
mod speed_medium {
    use super::run::{Mode, run_chip};
    use super::{ESP32, ESP32S3, seed};

    /// Cells of one random sequence (R4).
    const RANDOM: usize = 60;

    #[test]
    fn esp32_every_cell_runs() {
        // C3, C5 (R2, R3): all cells of the ESP32 matrix.
        run_chip(&ESP32, Mode::Plan);
    }

    #[test]
    fn esp32s3_every_cell_runs() {
        // C3, C5 (R2, R3): all cells of the ESP32-S3 matrix.
        run_chip(&ESP32S3, Mode::Plan);
    }

    #[test]
    fn esp32_random_sequence_passes() {
        // C7, C8 (R4): function changes across pins, seed printed.
        run_chip(&ESP32, Mode::Random(seed(), RANDOM));
    }

    #[test]
    fn esp32s3_random_sequence_passes() {
        // C7, C8 (R4).
        run_chip(&ESP32S3, Mode::Random(seed(), RANDOM));
    }

    // TC-086-1: emu#086 done, `#[ignore]` removed, body unchanged.
    #[test]
    fn esp32_gap_086() {
        // R5: the cells of emu#086; fail until it is done.
        run_chip(&ESP32, Mode::Gap("emu#086"));
    }

    // TC-086-1: emu#086 done, `#[ignore]` removed, body unchanged.
    #[test]
    fn esp32s3_gap_086() {
        // R5: the cells of emu#086; fail until it is done.
        run_chip(&ESP32S3, Mode::Gap("emu#086"));
    }

    // TC-087-1: emu#087 done, `#[ignore]` removed, body unchanged.
    #[test]
    fn esp32_gap_087() {
        // R5: the cells of emu#087; fail until it is done.
        run_chip(&ESP32, Mode::Gap("emu#087"));
    }

    // TC-087-1: emu#087 done, `#[ignore]` removed, body unchanged.
    #[test]
    fn esp32s3_gap_087() {
        // R5: the cells of emu#087; fail until it is done.
        run_chip(&ESP32S3, Mode::Gap("emu#087"));
    }

    // TC-088-1: emu#088 done, `#[ignore]` removed, body unchanged.
    #[test]
    fn esp32_gap_088() {
        // R5: the cells of emu#088; fail until it is done.
        run_chip(&ESP32, Mode::Gap("emu#088"));
    }

    // TC-088-1: emu#088 done, `#[ignore]` removed, body unchanged.
    #[test]
    fn esp32s3_gap_088() {
        // R5: the cells of emu#088; fail until it is done.
        run_chip(&ESP32S3, Mode::Gap("emu#088"));
    }

    // TC-089-1: emu#089 done, `#[ignore]` removed, body unchanged.
    #[test]
    fn esp32_gap_089() {
        // R5: the cells of emu#089; fail until it is done.
        run_chip(&ESP32, Mode::Gap("emu#089"));
    }

    // TC-089-1: emu#089 done, `#[ignore]` removed, body unchanged.
    #[test]
    fn esp32s3_gap_089() {
        // R5: the cells of emu#089; fail until it is done.
        run_chip(&ESP32S3, Mode::Gap("emu#089"));
    }

    // TC-090-1: emu#090 done, `#[ignore]` removed, body unchanged.
    #[test]
    fn esp32_gap_090() {
        // R5: the cells of emu#090; fail until it is done.
        run_chip(&ESP32, Mode::Gap("emu#090"));
    }

    /// emu#087: push-pull keeps its own output, open-drain 0 drives 0,
    /// whatever the host drives (C2, R2).
    mod drive {
        use super::super::run::{Bench, Kind};
        use super::super::{ESP32, ESP32S3, builtin};

        #[test]
        fn push_pull_and_open_drain_low_keep_their_own_level() {
            for chip in [&ESP32, &ESP32S3] {
                let mut bench = Bench::open(chip, &builtin(chip.id), Kind::In, false);
                bench.start_cell();
                for (host, line, want) in [
                    (0, "4 push-pull 1", "ok 1"),
                    (1, "4 push-pull 0", "ok 0"),
                    (1, "4 open-drain 0", "ok 0"),
                ] {
                    bench.drive(4, host);
                    if let Err(e) = bench.expect(line, want) {
                        panic!("{}: host drives {host}: {e}", chip.id);
                    }
                }
                bench.close();
            }
        }
    }

    /// emu#090: ESP32 UART pins through the GPIO matrix, negative checks
    /// (C2). The positive cells run in `esp32_gap_090` and the every-cell
    /// test.
    mod uart {
        use super::super::run::{Bench, Kind, name};
        use super::super::{ESP32, builtin};
        use lohuwika_emu_bridge::protocol::Message;

        #[test]
        fn esp32_uart_tx_leaves_the_io_mux_pin() {
            // UART1 TX routed to GPIO4: bytes on GPIO4 only, none on the
            // IO_MUX pin GPIO10.
            let mut bench = Bench::open(&ESP32, &builtin("esp32"), Kind::Out, false);
            bench.start_cell();
            let reply = bench.expect("4 uart-tx 55", "ok").unwrap();
            let pins: Vec<String> = reply
                .events
                .iter()
                .filter_map(|m| match m {
                    Message::Uart(u) => Some(u.pin.clone()),
                    _ => None,
                })
                .collect();
            assert_eq!(pins, [name(4)]);
            bench.close();
        }

        #[test]
        fn esp32_uart_rx_on_a_pad_without_route_is_dropped() {
            // UART1 RX routed to GPIO4: bytes on GPIO5 reach no UART, the
            // firmware reads nothing, EMU013 once for GPIO5, the session
            // goes on.
            let mut bench = Bench::open(&ESP32, &builtin("esp32"), Kind::In, false);
            for _ in 0..2 {
                bench.start_cell();
                bench.expect("4 uart-rx 1", "ok").unwrap();
                bench.send_bytes(5, b"x");
                let reply = bench.next_line().unwrap();
                assert_eq!(reply.text, "rx ");
            }
            bench.start_cell();
            bench.expect("4 reset", "ok").unwrap();
            let stderr = bench.close();
            let warning =
                "warning EMU013: UART RX bytes on GPIO5 dropped, no UART listens on this pin\n";
            assert_eq!(stderr.matches(warning).count(), 1, "{stderr}");
        }
    }

    /// R5: today's behaviour of each gap (fails once the gap is fixed; then the
    /// ignored gap test loses its `#[ignore]` and this test goes). No gap is
    /// open since emu#090; the next one adds its test here.
    mod today {
        // TC-086-1: `pull_up_today` (GPIO4 open with the pull-up read 0)
        // removed with emu#086 (rd.md R3); the gap tests above check it.

        // TC-087-1: `open_drain_today` (host at 0, open-drain 1 read its own
        // 1) removed with emu#087 (rd.md R4); the gap tests above check it.

        // TC-088-1: `i2c_today` (an address probe gave no edge on SCL)
        // removed with emu#088 (rd.md R2); the gap tests above check it.

        // TC-089-1: `spi_today` (the transfer timed out, no edge) removed
        // with emu#089 (rd.md R3); the gap tests above check it.

        // TC-090-1: `esp32_uart_today` (UART1 TX routed to GPIO4 came out on
        // GPIO10, input on GPIO4 was P0010, UART0 did not move) removed with
        // emu#090 (rd.md R3); `esp32_gap_090` and `uart` above check it.
    }

    /// emu#074: DAC and touch beside the matrix cells (those run in the
    /// every-cell tests).
    mod dac_touch {
        use super::super::run::{Bench, Kind, touch_answer};
        use super::super::{Chip, ESP32, ESP32S3, builtin};
        use crate::client::Client;
        use crate::common::{finish, read_listening, spawn_in};
        use lohuwika_emu_bridge::protocol::{Encoding, Message};

        fn open(chip: &'static Chip, kind: Kind) -> Bench<'static> {
            let mut bench = Bench::open(chip, &builtin(chip.id), kind, false);
            bench.start_cell();
            bench
        }

        #[test]
        fn the_same_code_again_and_off_twice_send_nothing() {
            // C2: only changes are reported; the other DAC stays silent.
            let mut bench = open(&ESP32, Kind::Dac);
            let analog = |events: &[Message]| -> Vec<(String, bool)> {
                events
                    .iter()
                    .filter_map(|m| match m {
                        Message::Analog { pin, volts, .. } => Some((pin.clone(), volts.is_some())),
                        _ => None,
                    })
                    .collect()
            };
            let on = bench.expect("26 dac 128", "ok").unwrap();
            assert_eq!(
                analog(&on.events).last(),
                Some(&("GPIO26".to_string(), true))
            );
            assert!(analog(&on.events).iter().all(|(pin, _)| pin == "GPIO26"));
            let again = bench.expect("26 dac 128", "ok").unwrap();
            assert_eq!(analog(&again.events), []);
            let off = bench.expect("26 dac off", "ok").unwrap();
            assert_eq!(analog(&off.events), [("GPIO26".to_string(), false)]);
            let off = bench.expect("26 dac off", "ok").unwrap();
            assert_eq!(analog(&off.events), []);
            bench.close();
        }

        #[test]
        fn a_reset_by_en_switches_the_dac_off() {
            // C2: `EN` low is the end of the output, at that time.
            let chip = "esp32";
            let mut child = spawn_in(
                &crate::root(),
                &[
                    "serve",
                    "--target",
                    chip,
                    "--firmware",
                    "downloads/examples/esp32/matrix.bin",
                    "--encoding",
                    "json",
                ],
            );
            let spec = read_listening(&mut child).unwrap();
            let mut client = Client::connect(&spec, Encoding::Json);
            client.hello_with(&["dac", "uart"]);
            client.no_drain();
            client.pinmap_modes(
                chip,
                &[
                    ("GPIO1", "out"),
                    ("GPIO3", "in"),
                    ("GPIO25", "dac"),
                    ("EN", "in"),
                ],
            );
            const MS: u64 = 1_000_000_000;
            while client.accepted_time() < 200 * MS {
                let until = client.accepted_time() + MS;
                client.advance(until).unwrap();
            }
            client.send(&Message::Uart(lohuwika_emu_bridge::protocol::Uart {
                t: client.accepted_time(),
                pin: "GPIO3".to_string(),
                baud: 115_200,
                format: "8N1".to_string(),
                data: b"25 dac 128\n".to_vec(),
            }));
            let mut volts = Vec::new();
            let mut run = |client: &mut Client, until: u64| {
                while client.accepted_time() < until {
                    for message in client.advance(until).unwrap() {
                        if let Message::Analog { t, pin, volts: v } = message {
                            volts.push((t, pin, v));
                        }
                    }
                }
            };
            run(&mut client, 250 * MS);
            client.send(&Message::Edge {
                t: 260 * MS,
                pin: "EN".to_string(),
                level: 0,
            });
            run(&mut client, 270 * MS);
            client.bye();
            let (code, _, stderr) = finish(child);
            assert_eq!(code, Some(0), "{stderr}");
            let last = volts.last().unwrap();
            assert_eq!(last, &(260 * MS, "GPIO25".to_string(), None), "{volts:?}");
            let on = volts[volts.len() - 2].2.unwrap();
            assert!((on - 3.3 * 128.0 / 255.0).abs() < 1e-6, "{volts:?}");
        }

        #[test]
        fn the_cosine_generator_is_emu017() {
            // C2: not modelled. One warning names SENS_SAR_DAC_CTRL1, the
            // session goes on; the static output gives none.
            let mut bench = open(&ESP32, Kind::Dac);
            bench.expect("25 dac 128", "ok").unwrap();
            bench.expect("25 dac off", "ok").unwrap();
            for _ in 0..2 {
                bench.expect("25 dac tone", "ok").unwrap();
            }
            bench.expect("25 dac 256", "err bad-arg").unwrap();
            let stderr = bench.close();
            let warning = "EMU017: write to unmodelled register 0x3ff48898 ignored";
            assert_eq!(stderr.matches(warning).count(), 1, "{stderr}");
        }

        #[test]
        fn the_esp32s3_has_no_dac() {
            // C2: no capability, no mode; the firmware gets no channel.
            let mut bench = open(&ESP32S3, Kind::Out);
            let reply = bench.expect("17 dac 128", "err not-allowed").unwrap();
            assert!(
                !reply
                    .events
                    .iter()
                    .any(|m| matches!(m, Message::Analog { .. })),
                "{:?}",
                reply.events
            );
            bench.close();
            for (chip, caps, pin, mode, why) in [
                (&ESP32S3, &["dac"][..], "GPIO17", "dac", "not offered"),
                (&ESP32, &["dac"], "GPIO27", "dac", "not offered"),
                (&ESP32, &["touch"], "GPIO25", "touch", "not offered"),
                // An engine that did not offer the capability.
                (&ESP32, &[], "GPIO25", "dac", "not offered"),
            ] {
                let firmware = format!("downloads/examples/{}/matrix.bin", chip.id);
                let mut child = spawn_in(
                    &crate::root(),
                    &["serve", "--target", chip.id, "--firmware", &firmware],
                );
                let spec = read_listening(&mut child).unwrap();
                let mut client = Client::connect(&spec, Encoding::Cbor);
                let hello = client.hello_with(caps);
                let offers = hello.capabilities.iter().any(|cap| cap == "dac");
                assert_eq!(offers, chip.id == "esp32" && caps.contains(&"dac"));
                client.pinmap_modes(chip.id, &[(pin, mode)]);
                let (code, text) = client.expect_error(crate::client::STEP);
                assert_eq!(code, "P0010");
                assert_eq!(
                    text,
                    format!(
                        "invalid value for 'pins[0].mode' in 'pinmap': mode '{mode}' {why} by \
                         pin '{pin}'"
                    )
                );
                assert_eq!(finish(child).0, Some(1));
            }
        }

        #[test]
        fn a_touched_pad_leaves_the_others_untouched() {
            // C3, C4: GPIO4 touched; GPIO13 on the other scan has no value.
            for chip in [&ESP32, &ESP32S3] {
                let mut bench = open(chip, Kind::Touch);
                bench.drive(4, 1);
                for (gpio, touched) in [(4, true), (13, false), (4, true)] {
                    bench.start_cell();
                    let line = format!("{gpio} touch");
                    if let Err(e) = bench.expect(&line, touch_answer(chip, touched)) {
                        panic!("{}: {e}", chip.id);
                    }
                }
                bench.start_cell();
                bench.expect("18 touch", "err not-allowed").unwrap();
                bench.close();
            }
        }

        #[test]
        fn a_pad_without_the_mode_touch_reads_untouched() {
            // C4: a level on an `in` pin is no touch; the run goes on.
            for chip in [&ESP32, &ESP32S3] {
                let mut bench = open(chip, Kind::In);
                bench.drive(4, 1);
                if let Err(e) = bench.expect("4 touch", touch_answer(chip, false)) {
                    panic!("{}: {e}", chip.id);
                }
                bench.close();
            }
        }
    }

    /// emu#088 R1: the wire of an address probe of 0x3c (no device) with SCL
    /// on GPIO4 and SDA on the partner pin, both chips.
    mod i2c {
        use super::super::run::{Bench, Kind};
        use super::super::{Chip, ESP32, ESP32S3, builtin, i2c_wire};

        fn probe(chip: &Chip) {
            let mut bench = Bench::open(chip, &builtin(chip.id), Kind::Out, false);
            bench.start_cell();
            // Negative (no device answers): NACK, ESP_ERR_NOT_FOUND (261),
            // no hang (cell limit).
            let reply = match bench.expect("4 i2c", "ok 261") {
                Ok(reply) => reply,
                Err(e) => panic!("{}: {e}", chip.id),
            };
            let sda = chip.partners.0;
            let (bits, rises) = match i2c_wire(&reply.edges(4), &reply.edges(sda)) {
                Ok(wire) => wire,
                Err(e) => panic!("{}: SCL GPIO4, SDA GPIO{sda}: {e}", chip.id),
            };
            // Address 0x3c and write bit (0x78), then the released ACK bit
            // (NACK): 9 clocks.
            assert_eq!(bits, [0, 1, 1, 1, 1, 0, 0, 0, 1], "{}", chip.id);
            // 100 kHz within 1 %: 8 periods between the first and the ninth
            // rising edge.
            let period = (rises[8] - rises[0]) / 8;
            assert!(
                (9_900_000..=10_100_000).contains(&period),
                "{}: SCL period {period} ps, expected 10 us",
                chip.id
            );
            // Negative: a pin without the I2C signals shows no edge.
            assert_eq!(reply.edges(5), [], "{}", chip.id);
            bench.close();
        }

        #[test]
        fn esp32_address_probe_on_the_pins() {
            probe(&ESP32);
        }

        #[test]
        fn esp32s3_address_probe_on_the_pins() {
            probe(&ESP32S3);
        }
    }

    /// emu#089 R1: one byte 0xa5 at 1 MHz, mode 0, SCLK on GPIO4, MOSI on
    /// the partner pin, both chips.
    mod spi {
        use super::super::run::{Bench, Kind};
        use super::super::{Chip, ESP32, ESP32S3, builtin, spi_wire};

        /// 1 ms in ps.
        const MS: u64 = 1_000_000_000;

        fn byte_out(chip: &Chip) {
            let mut bench = Bench::open(chip, &builtin(chip.id), Kind::Out, false);
            bench.start_cell();
            let reply = match bench.expect("4 spi-out", "ok") {
                Ok(reply) => reply,
                Err(e) => panic!("{}: {e}", chip.id),
            };
            let mosi = chip.partners.0;
            let sclk = reply.edges(4);
            let (bits, rises) = match spi_wire(&sclk, &reply.edges(mosi)) {
                Ok(wire) => wire,
                Err(e) => panic!("{}: SCLK GPIO4, MOSI GPIO{mosi}: {e}", chip.id),
            };
            // 8 clock pulses, 0xa5 MSB first.
            assert_eq!(sclk.len(), 16, "{}: SCLK edges {sclk:?}", chip.id);
            assert_eq!(bits, [1, 0, 1, 0, 0, 1, 0, 1], "{}", chip.id);
            // 1 MHz within 1 %: 7 periods between the first and the eighth
            // rising edge.
            let period = (rises[7] - rises[0]) / 7;
            assert!(
                (990_000..=1_010_000).contains(&period),
                "{}: SCLK period {period} ps, expected 1 us",
                chip.id
            );
            // The transfer ends within 1 ms, and the firmware has its end
            // (the answer) within 1 ms after the last edge. The bus and device
            // setup before the first edge is not part of the transfer.
            let (first, last) = (sclk[0].0, sclk[sclk.len() - 1].0);
            assert!(
                last - first < MS && reply.answered - last < MS,
                "{}: SCLK from {} ps to {} ps, answer at {} ps after the command",
                chip.id,
                first - reply.sent,
                last - reply.sent,
                reply.answered - reply.sent
            );
            // Negative: a pin without the SPI signals shows no edge.
            assert_eq!(reply.edges(5), [], "{}", chip.id);
            bench.close();
        }

        #[test]
        fn esp32_byte_on_the_pins() {
            byte_out(&ESP32);
        }

        #[test]
        fn esp32s3_byte_on_the_pins() {
            byte_out(&ESP32S3);
        }
    }
}
