// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Chip matrix (emu#078): what the real chip can do, per GPIO and function,
//! plus memory, non-volatile storage and modules. One file per chip in
//! `bridge/data/matrix/<chip>.toml`, built into the program. Format and
//! rules: `docs/chip-matrix.md`. Tests of emu#079 (pin functions) and
//! emu#080 (memory, NVS) are generated from it. Bad file: `EMU090`
//! `matrix <file>: <field>: <reason>`.

mod toml;

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use crate::Error;
use crate::module::PsramMode;
use toml::{Table, Value};

/// Format version this loader reads (`schema = 1`).
pub const SCHEMA: i64 = 1;

/// Chips with a built-in matrix file.
pub const CHIPS: [&str; 2] = ["esp32", "esp32s3"];

const ESP32: &str = include_str!("../data/matrix/esp32.toml");
const ESP32S3: &str = include_str!("../data/matrix/esp32s3.toml");

/// The built-in file text of `chip`.
pub fn builtin_text(chip: &str) -> Option<&'static str> {
    match chip {
        "esp32" => Some(ESP32),
        "esp32s3" => Some(ESP32S3),
        _ => None,
    }
}

/// The built-in matrix of `chip` (`<chip>.toml`); `None`: no file.
pub fn builtin(chip: &str) -> Option<Result<Matrix, Error>> {
    builtin_text(chip).map(|text| parse(&format!("{chip}.toml"), text))
}

/// Reads and checks a matrix file. `<file>` in errors is the file name.
pub fn load(path: &Path) -> Result<Matrix, Error> {
    let file = path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    let text = std::fs::read_to_string(path).map_err(|error| Error::Matrix {
        text: format!("matrix {file}: file: cannot read: {error}"),
    })?;
    parse(&file, &text)
}

/// One function a GPIO can have. Names as in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Function {
    Input,
    Output,
    InputOnly,
    PullUp,
    PullDown,
    OpenDrain,
    /// PWM output of the LED PWM controller (LEDC), routed by the GPIO matrix.
    Pwm,
    UartTx,
    UartRx,
    /// SCL and SDA (open-drain, both directions).
    I2c,
    /// SPI master outputs (SCLK, MOSI, CS).
    SpiOut,
    /// SPI master input (MISO).
    SpiIn,
    Adc,
    Dac,
    Touch,
    /// Latched at reset.
    Strapping,
    /// SPI0/1 bus to flash and PSRAM.
    SpiMem,
    /// Extra pins of quad PSRAM outside the SPI0/1 bus (ESP32 GPIO16, GPIO17).
    Psram,
    /// Upper data lines and DQS of octal PSRAM.
    OctalPsram,
}

impl Function {
    pub const ALL: [Self; 19] = [
        Self::Input,
        Self::Output,
        Self::InputOnly,
        Self::PullUp,
        Self::PullDown,
        Self::OpenDrain,
        Self::Pwm,
        Self::UartTx,
        Self::UartRx,
        Self::I2c,
        Self::SpiOut,
        Self::SpiIn,
        Self::Adc,
        Self::Dac,
        Self::Touch,
        Self::Strapping,
        Self::SpiMem,
        Self::Psram,
        Self::OctalPsram,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Output => "output",
            Self::InputOnly => "input-only",
            Self::PullUp => "pull-up",
            Self::PullDown => "pull-down",
            Self::OpenDrain => "open-drain",
            Self::Pwm => "pwm",
            Self::UartTx => "uart-tx",
            Self::UartRx => "uart-rx",
            Self::I2c => "i2c",
            Self::SpiOut => "spi-out",
            Self::SpiIn => "spi-in",
            Self::Adc => "adc",
            Self::Dac => "dac",
            Self::Touch => "touch",
            Self::Strapping => "strapping",
            Self::SpiMem => "spi-mem",
            Self::Psram => "psram",
            Self::OctalPsram => "octal-psram",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.as_str() == name)
    }

    /// Attributes are facts about the pin, not something firmware runs:
    /// `input-only`, `strapping` and the memory bus pins.
    pub const fn is_attribute(self) -> bool {
        matches!(
            self,
            Self::InputOnly | Self::Strapping | Self::SpiMem | Self::Psram | Self::OctalPsram
        )
    }

    /// Needs an output driver.
    const fn drives(self) -> bool {
        matches!(
            self,
            Self::Output
                | Self::PullUp
                | Self::PullDown
                | Self::OpenDrain
                | Self::Pwm
                | Self::UartTx
                | Self::I2c
                | Self::SpiOut
                | Self::Dac
        )
    }
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A document the entries cite: a datasheet (`title`, `version`) or an
/// ESP-IDF file (`file`, `tag`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub id: String,
    pub title: Option<String>,
    pub version: Option<String>,
    pub file: Option<String>,
    pub tag: Option<String>,
}

/// ADC unit (1 or 2) and channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AdcChannel {
    pub unit: u32,
    pub channel: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gpio {
    pub gpio: u32,
    /// In file order.
    pub functions: Vec<Function>,
    pub adc: Option<AdcChannel>,
    /// Touch channel number of the datasheet.
    pub touch: Option<u32>,
    /// DAC output number of the datasheet (`DAC_1`, `DAC_2`).
    pub dac: Option<u32>,
    pub source: String,
}

impl Gpio {
    pub fn has(&self, function: Function) -> bool {
        self.functions.contains(&function)
    }

    /// `GPIO<n>`.
    pub fn name(&self) -> String {
        format!("GPIO{}", self.gpio)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Memory {
    pub sram_kib: u32,
    pub rom_kib: u32,
    pub rtc_fast_kib: u32,
    pub rtc_slow_kib: u32,
    pub efuse_bits: u32,
    /// External RAM the CPU can map into data space at a time.
    pub psram_map_mib: u32,
    pub source: String,
}

/// Non-volatile storage. Both chips: NVS in flash, no EEPROM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Storage {
    /// Only `nvs-flash` today.
    pub kind: String,
    /// Flash sector = NVS page.
    pub sector_bytes: u32,
    pub entry_bytes: u32,
    pub entries_per_page: u32,
    /// `nvs` partition of the ESP-IDF default partition table.
    pub default_partition_bytes: u32,
    pub eeprom: bool,
    pub source: String,
}

/// Effective input range of one attenuation setting, in mV.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Atten {
    pub atten: u32,
    pub min_mv: u32,
    pub max_mv: u32,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adc {
    pub units: u32,
    pub min_bits: u32,
    pub max_bits: u32,
    pub atten: Vec<Atten>,
    pub source: String,
}

/// LED PWM controller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledc {
    pub channels: u32,
    pub timers: u32,
    pub max_duty_bits: u32,
    pub source: String,
}

/// Default (IO_MUX) pins of one UART.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UartPins {
    pub uart: u32,
    pub tx: u32,
    pub rx: u32,
    pub source: String,
}

/// One module: memory sizes and the GPIOs a board cannot use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleEntry {
    pub name: String,
    pub flash_mib: u32,
    pub psram_mib: u32,
    pub psram_mode: PsramMode,
    /// Used by the flash of the module.
    pub flash_pins: Vec<u32>,
    /// Used by the PSRAM (not already in `flash_pins`).
    pub psram_pins: Vec<u32>,
    /// Pads of the chip without a module pin (not used by flash or PSRAM).
    pub not_led_out: Vec<u32>,
    pub source: String,
}

impl ModuleEntry {
    /// `flash` or `PSRAM` when the module uses `gpio` itself.
    pub fn reserved(&self, gpio: u32) -> Option<&'static str> {
        if self.flash_pins.contains(&gpio) {
            Some("flash")
        } else if self.psram_pins.contains(&gpio) {
            Some("PSRAM")
        } else {
            None
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    /// File name used in errors.
    pub file: String,
    /// Target id, e.g. `esp32`.
    pub chip: String,
    pub name: String,
    pub gpio_count: u32,
    pub source: String,
    pub sources: Vec<Source>,
    /// `[function.<name>]`: where the pin rule of each function comes from.
    pub function_sources: Vec<(Function, String)>,
    /// Sorted by GPIO number.
    pub gpios: Vec<Gpio>,
    pub memory: Memory,
    pub storage: Storage,
    pub adc: Adc,
    pub ledc: Ledc,
    pub uarts: Vec<UartPins>,
    pub modules: Vec<ModuleEntry>,
}

impl Matrix {
    pub fn gpio(&self, gpio: u32) -> Option<&Gpio> {
        self.gpios.iter().find(|g| g.gpio == gpio)
    }

    /// GPIO numbers with `function`, ascending.
    pub fn pins_with(&self, function: Function) -> Vec<u32> {
        self.gpios
            .iter()
            .filter(|g| g.has(function))
            .map(|g| g.gpio)
            .collect()
    }

    /// Every (GPIO, function) cell, attributes included, in file order.
    pub fn cells(&self) -> Vec<(u32, Function)> {
        self.gpios
            .iter()
            .flat_map(|g| g.functions.iter().map(|f| (g.gpio, *f)))
            .collect()
    }

    pub fn module(&self, name: &str) -> Option<&ModuleEntry> {
        self.modules.iter().find(|m| m.name == name)
    }

    pub fn function_source(&self, function: Function) -> Option<&str> {
        self.function_sources
            .iter()
            .find(|(f, _)| *f == function)
            .map(|(_, source)| source.as_str())
    }
}

/// Error context: the file name.
struct Cx<'a> {
    file: &'a str,
}

impl Cx<'_> {
    fn err(&self, field: &str, reason: impl fmt::Display, line: usize) -> Error {
        let at = if line == 0 {
            String::new()
        } else {
            format!(" (line {line})")
        };
        Error::Matrix {
            text: format!("matrix {}: {field}: {reason}{at}", self.file),
        }
    }

    /// Checks that `table` has only `keys`.
    fn only(&self, table: &Table, keys: &[&str]) -> Result<(), Error> {
        for (key, line, _) in &table.entries {
            if !keys.contains(&key.as_str()) {
                return Err(self.err(key, "unknown key", *line));
            }
        }
        Ok(())
    }

    fn value<'t>(&self, table: &'t Table, key: &str) -> Result<(usize, &'t Value), Error> {
        table
            .get(key)
            .ok_or_else(|| self.err(key, "missing", table.line))
    }

    fn int(&self, table: &Table, key: &str) -> Result<u32, Error> {
        match self.value(table, key)? {
            (line, Value::Int(n)) => {
                u32::try_from(*n).map_err(|_| self.err(key, format!("{n} out of range"), line))
            }
            (line, other) => {
                Err(self.err(key, format!("expected integer, got {}", other.kind()), line))
            }
        }
    }

    fn opt_int(&self, table: &Table, key: &str) -> Result<Option<u32>, Error> {
        if table.get(key).is_none() {
            return Ok(None);
        }
        self.int(table, key).map(Some)
    }

    fn string(&self, table: &Table, key: &str) -> Result<String, Error> {
        match self.value(table, key)? {
            (_, Value::Str(text)) => Ok(text.clone()),
            (line, other) => {
                Err(self.err(key, format!("expected string, got {}", other.kind()), line))
            }
        }
    }

    fn opt_string(&self, table: &Table, key: &str) -> Result<Option<String>, Error> {
        if table.get(key).is_none() {
            return Ok(None);
        }
        self.string(table, key).map(Some)
    }

    fn bool(&self, table: &Table, key: &str) -> Result<bool, Error> {
        match self.value(table, key)? {
            (_, Value::Bool(b)) => Ok(*b),
            (line, other) => {
                Err(self.err(key, format!("expected boolean, got {}", other.kind()), line))
            }
        }
    }

    fn ints(&self, table: &Table, key: &str) -> Result<Vec<u32>, Error> {
        let (line, value) = self.value(table, key)?;
        let Value::Array(items) = value else {
            return Err(self.err(key, format!("expected array, got {}", value.kind()), line));
        };
        items
            .iter()
            .map(|item| match item {
                Value::Int(n) => {
                    u32::try_from(*n).map_err(|_| self.err(key, format!("{n} out of range"), line))
                }
                other => {
                    Err(self.err(key, format!("expected integer, got {}", other.kind()), line))
                }
            })
            .collect()
    }

    fn strings(&self, table: &Table, key: &str) -> Result<Vec<String>, Error> {
        let (line, value) = self.value(table, key)?;
        let Value::Array(items) = value else {
            return Err(self.err(key, format!("expected array, got {}", value.kind()), line));
        };
        items
            .iter()
            .map(|item| match item {
                Value::Str(text) => Ok(text.clone()),
                other => Err(self.err(key, format!("expected string, got {}", other.kind()), line)),
            })
            .collect()
    }

    fn table<'t>(&self, table: &'t Table, key: &str) -> Result<&'t Table, Error> {
        match self.value(table, key)? {
            (_, Value::Table(inner)) => Ok(inner),
            (line, other) => {
                Err(self.err(key, format!("expected table, got {}", other.kind()), line))
            }
        }
    }

    /// `[[key]]` tables; missing: empty.
    fn tables<'t>(&self, table: &'t Table, key: &str) -> Result<&'t [Table], Error> {
        match table.get(key) {
            None => Ok(&[]),
            Some((_, Value::Tables(list))) => Ok(list),
            Some((line, other)) => Err(self.err(
                key,
                format!("expected array of tables, got {}", other.kind()),
                line,
            )),
        }
    }

    /// `source = "<id> <where>; ..."`: every id defined, every reference
    /// names a section or symbol.
    fn source(&self, table: &Table, ids: &[Source]) -> Result<String, Error> {
        let text = self.string(table, "source")?;
        let line = table.line_of("source");
        if text.trim().is_empty() {
            return Err(self.err("source", "empty", line));
        }
        for reference in text.split(';') {
            let reference = reference.trim();
            let (id, place) = reference.split_once(' ').unwrap_or((reference, ""));
            if !ids.iter().any(|s| s.id == id) {
                return Err(self.err("source", format!("unknown source '{id}'"), line));
            }
            if place.trim().is_empty() {
                return Err(self.err(
                    "source",
                    format!("'{reference}' names no section or symbol"),
                    line,
                ));
            }
        }
        Ok(text)
    }
}

/// Parses and checks a matrix file. `file` names it in errors.
pub fn parse(file: &str, text: &str) -> Result<Matrix, Error> {
    let cx = Cx { file };
    let root = toml::parse(text).map_err(|e| cx.err("syntax", e.reason, e.line))?;
    cx.only(
        &root,
        &[
            "schema",
            "chip",
            "name",
            "gpio_count",
            "source",
            "sources",
            "function",
            "memory",
            "storage",
            "adc",
            "ledc",
            "uart",
            "module",
            "gpio",
        ],
    )?;
    let schema = match cx.value(&root, "schema")? {
        (_, Value::Int(n)) => *n,
        (line, other) => {
            return Err(cx.err(
                "schema",
                format!("expected integer, got {}", other.kind()),
                line,
            ));
        }
    };
    if schema != SCHEMA {
        let line = root.line_of("schema");
        return Err(cx.err(
            "schema",
            format!("unsupported {schema}, expected {SCHEMA}"),
            line,
        ));
    }

    let sources = parse_sources(&cx, cx.table(&root, "sources")?)?;
    let function_sources = parse_function_sources(&cx, cx.table(&root, "function")?, &sources)?;
    let gpios = parse_gpios(&cx, &root, &sources, &function_sources)?;

    let memory_table = cx.table(&root, "memory")?;
    cx.only(
        memory_table,
        &[
            "sram_kib",
            "rom_kib",
            "rtc_fast_kib",
            "rtc_slow_kib",
            "efuse_bits",
            "psram_map_mib",
            "source",
        ],
    )?;
    let memory = Memory {
        sram_kib: cx.int(memory_table, "sram_kib")?,
        rom_kib: cx.int(memory_table, "rom_kib")?,
        rtc_fast_kib: cx.int(memory_table, "rtc_fast_kib")?,
        rtc_slow_kib: cx.int(memory_table, "rtc_slow_kib")?,
        efuse_bits: cx.int(memory_table, "efuse_bits")?,
        psram_map_mib: cx.int(memory_table, "psram_map_mib")?,
        source: cx.source(memory_table, &sources)?,
    };

    let storage = parse_storage(&cx, cx.table(&root, "storage")?, &sources)?;
    let adc = parse_adc(&cx, cx.table(&root, "adc")?, &sources)?;
    if let Some(g) = gpios
        .iter()
        .find(|g| g.adc.is_some_and(|a| a.unit == 0 || a.unit > adc.units))
    {
        return Err(cx.err(
            "adc",
            format!("{} names a unit the chip does not have", g.name()),
            0,
        ));
    }

    let ledc_table = cx.table(&root, "ledc")?;
    cx.only(
        ledc_table,
        &["channels", "timers", "max_duty_bits", "source"],
    )?;
    let ledc = Ledc {
        channels: cx.int(ledc_table, "channels")?,
        timers: cx.int(ledc_table, "timers")?,
        max_duty_bits: cx.int(ledc_table, "max_duty_bits")?,
        source: cx.source(ledc_table, &sources)?,
    };

    let mut uarts = Vec::new();
    for table in cx.tables(&root, "uart")? {
        cx.only(table, &["uart", "tx", "rx", "source"])?;
        let uart = UartPins {
            uart: cx.int(table, "uart")?,
            tx: cx.int(table, "tx")?,
            rx: cx.int(table, "rx")?,
            source: cx.source(table, &sources)?,
        };
        for (pin, function) in [(uart.tx, Function::UartTx), (uart.rx, Function::UartRx)] {
            if !gpios.iter().any(|g| g.gpio == pin && g.has(function)) {
                return Err(cx.err(
                    "uart",
                    format!("UART{} pin GPIO{pin} has no {function}", uart.uart),
                    table.line,
                ));
            }
        }
        if uarts.iter().any(|u: &UartPins| u.uart == uart.uart) {
            return Err(cx.err("uart", format!("duplicate UART{}", uart.uart), table.line));
        }
        uarts.push(uart);
    }

    let modules = parse_modules(&cx, &root, &sources, &gpios)?;

    let gpio_count = cx.int(&root, "gpio_count")?;
    if usize::try_from(gpio_count).ok() != Some(gpios.len()) {
        let line = root.line_of("gpio_count");
        return Err(cx.err(
            "gpio_count",
            format!("{gpio_count} given, {} [[gpio]] entries", gpios.len()),
            line,
        ));
    }

    Ok(Matrix {
        file: file.to_string(),
        chip: cx.string(&root, "chip")?,
        name: cx.string(&root, "name")?,
        gpio_count,
        source: cx.source(&root, &sources)?,
        sources,
        function_sources,
        gpios,
        memory,
        storage,
        adc,
        ledc,
        uarts,
        modules,
    })
}

fn parse_sources(cx: &Cx, table: &Table) -> Result<Vec<Source>, Error> {
    let mut out = Vec::new();
    for (id, line, value) in &table.entries {
        let Value::Table(entry) = value else {
            return Err(cx.err("sources", format!("{id} is not a table"), *line));
        };
        cx.only(entry, &["title", "version", "file", "tag"])?;
        let source = Source {
            id: id.clone(),
            title: cx.opt_string(entry, "title")?,
            version: cx.opt_string(entry, "version")?,
            file: cx.opt_string(entry, "file")?,
            tag: cx.opt_string(entry, "tag")?,
        };
        let document = source.title.is_some() && source.version.is_some();
        let code = source.file.is_some() && source.tag.is_some();
        if document == code {
            return Err(cx.err(
                "sources",
                format!("{id} needs title and version, or file and tag"),
                entry.line,
            ));
        }
        out.push(source);
    }
    if out.is_empty() {
        return Err(cx.err("sources", "empty", table.line));
    }
    Ok(out)
}

fn parse_function_sources(
    cx: &Cx,
    table: &Table,
    sources: &[Source],
) -> Result<Vec<(Function, String)>, Error> {
    let mut out = Vec::new();
    for (name, line, value) in &table.entries {
        let Some(function) = Function::from_name(name) else {
            return Err(cx.err("function", format!("unknown {name}"), *line));
        };
        let Value::Table(entry) = value else {
            return Err(cx.err("function", format!("{name} is not a table"), *line));
        };
        cx.only(entry, &["source"])?;
        out.push((function, cx.source(entry, sources)?));
    }
    Ok(out)
}

/// Functions a pad without output driver cannot have.
fn check_pin_rules(cx: &Cx, gpio: &Gpio, line: usize) -> Result<(), Error> {
    let name = gpio.name();
    if !gpio.has(Function::Input) {
        return Err(cx.err("functions", format!("{name} has no input"), line));
    }
    if gpio.has(Function::InputOnly) {
        if let Some(f) = gpio.functions.iter().find(|f| f.drives()) {
            return Err(cx.err(
                "functions",
                format!("{name} is input-only and has {f}"),
                line,
            ));
        }
    } else if !gpio.has(Function::Output) {
        return Err(cx.err(
            "functions",
            format!("{name} has neither output nor input-only"),
            line,
        ));
    }
    for (function, present, key) in [
        (Function::Adc, gpio.adc.is_some(), "adc"),
        (Function::Touch, gpio.touch.is_some(), "touch"),
        (Function::Dac, gpio.dac.is_some(), "dac"),
    ] {
        match (gpio.has(function), present) {
            (true, false) => {
                return Err(cx.err(
                    key,
                    format!("{name} lists {function} without channel"),
                    line,
                ));
            }
            (false, true) => {
                return Err(cx.err(key, format!("{name} has a channel but no {function}"), line));
            }
            _ => {}
        }
    }
    Ok(())
}

fn parse_gpios(
    cx: &Cx,
    root: &Table,
    sources: &[Source],
    function_sources: &[(Function, String)],
) -> Result<Vec<Gpio>, Error> {
    let mut gpios: Vec<Gpio> = Vec::new();
    for table in cx.tables(root, "gpio")? {
        cx.only(
            table,
            &["gpio", "functions", "adc", "touch", "dac", "source"],
        )?;
        let number = cx.int(table, "gpio")?;
        if number > 63 {
            return Err(cx.err("gpio", format!("{number} out of range"), table.line));
        }
        if gpios.iter().any(|g| g.gpio == number) {
            return Err(cx.err("gpio", format!("duplicate GPIO{number}"), table.line));
        }
        let mut functions = Vec::new();
        let line = table.line_of("functions");
        for name in cx.strings(table, "functions")? {
            let Some(function) = Function::from_name(&name) else {
                return Err(cx.err("function", format!("unknown {name}"), line));
            };
            if functions.contains(&function) {
                return Err(cx.err(
                    "function",
                    format!("duplicate {name} on GPIO{number}"),
                    line,
                ));
            }
            if !function_sources.iter().any(|(f, _)| *f == function) {
                return Err(cx.err(
                    "function",
                    format!("{name} has no [function.{name}] entry"),
                    line,
                ));
            }
            functions.push(function);
        }
        let adc = match table.get("adc") {
            None => None,
            Some((line, _)) => match cx.ints(table, "adc")?.as_slice() {
                [unit, channel] => Some(AdcChannel {
                    unit: *unit,
                    channel: *channel,
                }),
                _ => return Err(cx.err("adc", "expected [unit, channel]", line)),
            },
        };
        let gpio = Gpio {
            gpio: number,
            functions,
            adc,
            touch: cx.opt_int(table, "touch")?,
            dac: cx.opt_int(table, "dac")?,
            source: cx.source(table, sources)?,
        };
        check_pin_rules(cx, &gpio, table.line)?;
        // Unit and channel; touch and DAC have no unit.
        let channels = |g: &Gpio| {
            [
                ("adc", g.adc.map(|a| (a.unit, a.channel))),
                ("touch", g.touch.map(|t| (0, t))),
                ("dac", g.dac.map(|d| (0, d))),
            ]
        };
        for (index, (key, mine)) in channels(&gpio).into_iter().enumerate() {
            if mine.is_some() && gpios.iter().any(|other| channels(other)[index].1 == mine) {
                return Err(cx.err(
                    key,
                    format!("{} repeats the channel of another GPIO", gpio.name()),
                    table.line,
                ));
            }
        }
        gpios.push(gpio);
    }
    if gpios.is_empty() {
        return Err(cx.err("gpio", "missing", 0));
    }
    gpios.sort_by_key(|g| g.gpio);
    Ok(gpios)
}

fn parse_storage(cx: &Cx, table: &Table, sources: &[Source]) -> Result<Storage, Error> {
    cx.only(
        table,
        &[
            "kind",
            "sector_bytes",
            "entry_bytes",
            "entries_per_page",
            "default_partition_bytes",
            "eeprom",
            "source",
        ],
    )?;
    let kind = cx.string(table, "kind")?;
    if kind != "nvs-flash" {
        let line = table.line_of("kind");
        return Err(cx.err("kind", format!("unknown {kind}"), line));
    }
    let storage = Storage {
        kind,
        sector_bytes: cx.int(table, "sector_bytes")?,
        entry_bytes: cx.int(table, "entry_bytes")?,
        entries_per_page: cx.int(table, "entries_per_page")?,
        default_partition_bytes: cx.int(table, "default_partition_bytes")?,
        eeprom: cx.bool(table, "eeprom")?,
        source: cx.source(table, sources)?,
    };
    if storage.sector_bytes == 0
        || !storage
            .default_partition_bytes
            .is_multiple_of(storage.sector_bytes)
        || storage
            .entry_bytes
            .checked_mul(storage.entries_per_page)
            .is_none_or(|bytes| bytes > storage.sector_bytes)
    {
        return Err(cx.err(
            "storage",
            "sizes do not fit: partition must be whole sectors, entries must fit a sector",
            table.line,
        ));
    }
    Ok(storage)
}

fn parse_adc(cx: &Cx, table: &Table, sources: &[Source]) -> Result<Adc, Error> {
    cx.only(table, &["units", "min_bits", "max_bits", "atten", "source"])?;
    let mut atten: Vec<Atten> = Vec::new();
    for entry in cx.tables(table, "atten")? {
        cx.only(entry, &["atten", "min_mv", "max_mv", "source"])?;
        let item = Atten {
            atten: cx.int(entry, "atten")?,
            min_mv: cx.int(entry, "min_mv")?,
            max_mv: cx.int(entry, "max_mv")?,
            source: cx.source(entry, sources)?,
        };
        if item.min_mv >= item.max_mv {
            return Err(cx.err("atten", "min_mv must be below max_mv", entry.line));
        }
        if atten.iter().any(|a| a.atten == item.atten) {
            return Err(cx.err("atten", format!("duplicate {}", item.atten), entry.line));
        }
        atten.push(item);
    }
    let adc = Adc {
        units: cx.int(table, "units")?,
        min_bits: cx.int(table, "min_bits")?,
        max_bits: cx.int(table, "max_bits")?,
        atten,
        source: cx.source(table, sources)?,
    };
    if adc.min_bits > adc.max_bits {
        return Err(cx.err("adc", "min_bits above max_bits", table.line));
    }
    Ok(adc)
}

fn parse_modules(
    cx: &Cx,
    root: &Table,
    sources: &[Source],
    gpios: &[Gpio],
) -> Result<Vec<ModuleEntry>, Error> {
    let mut modules: Vec<ModuleEntry> = Vec::new();
    for table in cx.tables(root, "module")? {
        cx.only(
            table,
            &[
                "name",
                "flash_mib",
                "psram_mib",
                "psram_mode",
                "flash_pins",
                "psram_pins",
                "not_led_out",
                "source",
            ],
        )?;
        let mode = cx.string(table, "psram_mode")?;
        let psram_mode = match mode.as_str() {
            "none" => PsramMode::None,
            "quad" => PsramMode::Quad,
            "octal" => PsramMode::Octal,
            other => {
                return Err(cx.err("psram_mode", format!("unknown {other}"), table.line));
            }
        };
        let module = ModuleEntry {
            name: cx.string(table, "name")?,
            flash_mib: cx.int(table, "flash_mib")?,
            psram_mib: cx.int(table, "psram_mib")?,
            psram_mode,
            flash_pins: cx.ints(table, "flash_pins")?,
            psram_pins: cx.ints(table, "psram_pins")?,
            not_led_out: cx.ints(table, "not_led_out")?,
            source: cx.source(table, sources)?,
        };
        let name = &module.name;
        if (module.psram_mode == PsramMode::None) != (module.psram_mib == 0)
            || (module.psram_mode == PsramMode::None && !module.psram_pins.is_empty())
        {
            return Err(cx.err(
                "psram_mode",
                format!("{name}: psram_mib, psram_mode and psram_pins do not match"),
                table.line,
            ));
        }
        let mut seen = BTreeSet::new();
        for (key, pins) in [
            ("flash_pins", &module.flash_pins),
            ("psram_pins", &module.psram_pins),
            ("not_led_out", &module.not_led_out),
        ] {
            for pin in pins {
                if !gpios.iter().any(|g| g.gpio == *pin) {
                    return Err(cx.err(
                        key,
                        format!("{name}: GPIO{pin} is not a pad of the chip"),
                        table.line,
                    ));
                }
                if !seen.insert(*pin) {
                    return Err(cx.err(key, format!("{name}: GPIO{pin} listed twice"), table.line));
                }
            }
        }
        if modules.iter().any(|m| m.name == module.name) {
            return Err(cx.err("module", format!("duplicate {name}"), table.line));
        }
        modules.push(module);
    }
    Ok(modules)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_files_load() {
        for chip in CHIPS {
            let matrix = builtin(chip).unwrap().unwrap();
            assert_eq!(matrix.chip, chip);
            assert_eq!(matrix.file, format!("{chip}.toml"));
        }
        assert!(builtin("atmega328p").is_none());
    }

    #[test]
    fn function_names_round_trip() {
        for f in Function::ALL {
            assert_eq!(Function::from_name(f.as_str()), Some(f));
        }
        assert_eq!(Function::from_name("PWM"), None);
        assert_eq!(Function::from_name(""), None);
    }
}
