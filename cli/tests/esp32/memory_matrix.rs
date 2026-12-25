// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Memory limits and NVS retention per chip matrix (emu#080) on `esp32` and
//! `esp32s3`. Sizes come from `bridge/data/matrix/<chip>.toml`; the firmware
//! `examples/components/lohuwika_memory` (commands and output format in its
//! header) is built by `scripts/build-examples-esp32.sh` as
//! `examples/<chip>/memory` and `examples/esp32s3/memory/octal`. Doc:
//! `docs/esp32-memory-matrix.md`.
//!
//! The firmware writes and reads; the host computes every expected byte,
//! digest and limit again and compares. Neither chip has EEPROM: data
//! survive in NVS in flash.
//!
//! Linux only: QEMU and the examples build only there (R10 of emu#006).

#[cfg(target_os = "linux")]
mod host {
    use std::collections::BTreeMap;

    use crate::validation_runtime::run::{CHIPS, Chip, End, MS, Run, vals};
    use lohuwika_emu_bridge::matrix::{self, Matrix, ModuleEntry};
    use lohuwika_emu_bridge::module::PsramMode;

    pub const KIB: i64 = 1024;
    pub const MIB: i64 = 1024 * 1024;
    pub const NVS_NOT_FOUND: i64 = 0x1102;
    pub const NVS_NOT_ENOUGH_SPACE: i64 = 0x1105;
    /// Bounds of R2: internal heap more than this.
    pub const INTERNAL_MIN: i64 = 204_800;
    /// Bounds of R2: margin below the SRAM and the mappable PSRAM.
    pub const MARGIN: i64 = 65_536;
    /// u32 "word" of `nvs_put`.
    pub const WORD: i64 = 0x080C_0FFE;
    /// Blob "big" of `nvs_put`.
    pub const BIG_BYTES: usize = 6000;
    /// Blobs "f<i>" of `nvs_fill`.
    pub const FILL_BYTES: usize = 64;
    /// Seed of the random NVS sequence; `LOHUWIKA_EMU_MATRIX_SEED` (as in
    /// emu#079) overrides it.
    pub const SEED: u32 = 80;
    pub const RAND_OPS: u32 = 200;

    pub fn chips() -> [Chip; 2] {
        CHIPS
    }

    pub fn matrix(chip: Chip) -> Matrix {
        matrix::builtin(chip.target).unwrap().unwrap()
    }

    /// Image for `module`: octal PSRAM needs its own build (ESP-IDF).
    pub fn firmware(chip: Chip, module: Option<&ModuleEntry>) -> &'static str {
        match (chip.target, module.map(|m| m.psram_mode)) {
            ("esp32", _) => "downloads/examples/esp32/memory.bin",
            (_, Some(PsramMode::Octal)) => "downloads/examples/esp32s3/memory/octal.bin",
            _ => "downloads/examples/esp32s3/memory.bin",
        }
    }

    /// Byte the firmware writes at `addr` (`lohuwika_memory_pattern`).
    pub const fn pattern(addr: u32) -> u8 {
        (addr ^ (addr >> 8) ^ (addr >> 16) ^ (addr >> 24) ^ 0xA5) as u8
    }

    /// FNV-1a 32.
    pub fn fnv(mut hash: u32, bytes: &[u8]) -> u32 {
        for byte in bytes {
            hash ^= u32::from(*byte);
            hash = hash.wrapping_mul(16_777_619);
        }
        hash
    }

    pub const FNV_START: u32 = 2_166_136_261;

    /// Blob bytes of key number `key` (`blob_byte`).
    pub fn blob(key: i64, len: usize) -> Vec<u8> {
        (0..len as i64)
            .map(|j| (key * 7 + j * 13 + 1) as u8)
            .collect()
    }

    /// A digest printed as signed int.
    pub const fn digest(value: i64) -> u32 {
        value as u32
    }

    /// `MEM <region> <addr> <byte>` lines.
    pub fn mem_lines(text: &str) -> Vec<(String, u32, u8)> {
        text.lines()
            .filter_map(|line| {
                let mut parts = line.trim_end().strip_prefix("MEM ")?.split(' ');
                let region = parts.next()?.to_string();
                let addr = u32::from_str_radix(parts.next()?, 16).ok()?;
                let byte = u8::from_str_radix(parts.next()?, 16).ok()?;
                Some((region, addr, byte))
            })
            .collect()
    }

    /// Output of `limits` on one module.
    #[derive(Clone, Debug)]
    pub struct Limits {
        pub module: String,
        pub vals: BTreeMap<String, i64>,
        pub mem: Vec<(String, u32, u8)>,
    }

    impl Limits {
        pub fn val(&self, key: &str) -> Result<i64, String> {
            self.vals
                .get(key)
                .copied()
                .ok_or_else(|| format!("{}: no 'VAL {key}'", self.module))
        }
    }

    /// Longest `advance` here. ESP32 NVS flash work runs about 100 times
    /// slower than real time on the host; 20 ms (`Run::until`) can take
    /// more than the 10 s wall-clock limit of one `advance`.
    const SLICE: u64 = 2 * MS;

    /// [`Run::until`] in slices of [`SLICE`].
    pub fn until(run: &mut Run, limit: u64, done: impl Fn(&str) -> bool) -> bool {
        while run.end == End::Alive && run.t_acc < limit {
            let next = (run.t_acc + SLICE).min(limit);
            if run.until(next, &done) {
                return true;
            }
        }
        done(&run.text())
    }

    /// Sends `command` and runs until its next `VAL <name>_done 1` or
    /// `limit` ps more; returns the text the command printed.
    pub fn command(run: &mut Run, command: &str, limit: u64) -> String {
        let name = command.split(' ').next().unwrap();
        let done = format!("VAL {name}_done 1");
        let mark = run.bytes.len();
        let before = run.text().matches(&done).count();
        run.send(command);
        let end = run.t_acc + limit;
        let finished = until(run, end, |text| text.matches(&done).count() > before);
        let bytes: Vec<u8> = run.bytes[mark..].iter().map(|(_, b)| *b).collect();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        assert!(
            finished && text.contains(&done),
            "{}: '{command}' not done ({:?}):\n{text}",
            run.chip.target,
            run.end
        );
        text
    }

    /// Resets the chip with EN (power stays, flash keeps its data) and runs
    /// to the next `VAL ready 1`.
    pub fn reset(run: &mut Run) {
        let boots = run.text().matches("VAL ready 1").count();
        run.input("EN", 0);
        run.run_for(MS);
        run.input("EN", 1);
        let limit = run.t_acc + 1_500 * MS;
        assert!(
            until(run, limit, |text| text.matches("VAL ready 1").count()
                > boots),
            "{}: no boot after EN ({:?}):\n{}",
            run.chip.target,
            run.end,
            run.text()
        );
    }

    /// Ends the session; it must end cleanly.
    pub fn finish(run: Run) {
        let target = run.chip.target;
        let (code, _, stderr) = run.finish();
        assert_eq!(code, Some(0), "{target}: {stderr}");
    }

    /// Boots `module` and runs `limits`.
    pub fn limits(chip: Chip, module: &ModuleEntry) -> Limits {
        let mut run = Run::boot(
            chip,
            firmware(chip, Some(module)),
            &["--module", &module.name],
        );
        let text = command(&mut run, "limits", 3_000 * MS);
        finish(run);
        Limits {
            module: module.name.clone(),
            vals: vals(&text),
            mem: mem_lines(&text),
        }
    }

    /// PSRAM of a module after the check.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Psram {
        Pass,
        /// The matrix lists no PSRAM for the module: not run, not a pass.
        NotPresent,
    }

    /// PSRAM bytes the CPU can map on `module`: module PSRAM, at most
    /// `psram_map_mib` of the chip.
    pub fn mappable(matrix: &Matrix, module: &ModuleEntry) -> i64 {
        i64::from(module.psram_mib.min(matrix.memory.psram_map_mib)) * MIB
    }

    /// R1: every byte read back equals the pattern; the pieces cover the
    /// heap; the flash bytes are the first and last of "memtest" and the
    /// last of the module flash.
    pub fn check_boundaries(
        matrix: &Matrix,
        module: &ModuleEntry,
        limits: &Limits,
    ) -> Result<Psram, String> {
        let name = &module.name;
        for (region, addr, byte) in &limits.mem {
            let want = pattern(*addr);
            if *byte != want {
                return Err(format!(
                    "{name}: {region}: byte 0x{byte:02x} at 0x{addr:08x}, written 0x{want:02x}"
                ));
            }
        }
        let count = |region: &str| limits.mem.iter().filter(|m| m.0 == region).count();
        // Internal: all of the heap taken in pieces, first and last byte of
        // each written. The heap gives at least 80 % of free in blocks
        // (headers, small rests below 16 bytes stay).
        let pieces = limits.val("internal_pieces")?;
        if pieces < 1 || count("internal") as i64 != 2 * pieces {
            return Err(format!(
                "{name}: internal: {pieces} pieces, {} bytes read back",
                count("internal")
            ));
        }
        let free = limits.val("internal_free")?;
        let bytes = limits.val("internal_bytes")?;
        if bytes > free || bytes < free * 8 / 10 {
            return Err(format!(
                "{name}: internal: {bytes} bytes taken of {free} free"
            ));
        }
        let spiram = limits.val("spiram_total")?;
        let psram = if module.psram_mib == 0 {
            if spiram != 0 || count("psram") != 0 {
                return Err(format!(
                    "{name}: psram: matrix none, firmware found {spiram} bytes"
                ));
            }
            Psram::NotPresent
        } else {
            if spiram == 0 {
                return Err(format!(
                    "{name}: psram: matrix {} MiB, firmware found none",
                    module.psram_mib
                ));
            }
            let pieces = limits.val("psram_pieces")?;
            let bytes = limits.val("psram_bytes")?;
            if pieces < 1 || count("psram") as i64 != 2 * pieces {
                return Err(format!(
                    "{name}: psram: {pieces} pieces, {} bytes read back",
                    count("psram")
                ));
            }
            if bytes > spiram || bytes > mappable(matrix, module) || bytes < spiram - MARGIN {
                return Err(format!("{name}: psram: {bytes} bytes taken of {spiram}"));
            }
            Psram::Pass
        };
        // Flash: "memtest" ends at the end of the image flash (header).
        let offset = limits.val("flash_partition_offset")?;
        let size = limits.val("flash_partition_size")?;
        let header = limits.val("flash_size")?;
        let flash: Vec<i64> = limits
            .mem
            .iter()
            .filter(|m| m.0 == "flash")
            .map(|m| i64::from(m.1))
            .collect();
        if flash != [offset, offset + size - 1] || offset + size != header {
            return Err(format!(
                "{name}: flash: bytes at {flash:x?}, partition 0x{offset:x} + 0x{size:x}, image flash 0x{header:x}"
            ));
        }
        for key in ["flash_first_err", "flash_last_err", "flash_end_err"] {
            if limits.val(key)? != 0 {
                return Err(format!("{name}: {key} {}", limits.val(key)?));
            }
        }
        let physical = i64::from(module.flash_mib) * MIB;
        let end: Vec<i64> = limits
            .mem
            .iter()
            .filter(|m| m.0 == "flash_end")
            .map(|m| i64::from(m.1))
            .collect();
        if limits.val("flash_physical")? != physical || end != [physical - 1] {
            return Err(format!(
                "{name}: flash_end: chip {} bytes, byte at {end:x?}, matrix {} MiB",
                limits.val("flash_physical")?,
                module.flash_mib
            ));
        }
        Ok(psram)
    }

    /// R2: totals inside the bounds of the matrix; `malloc(largest)` works,
    /// `malloc(total + 1)` is NULL.
    pub fn check_heap(
        matrix: &Matrix,
        module: &ModuleEntry,
        limits: &Limits,
    ) -> Result<Psram, String> {
        let name = &module.name;
        let sram = i64::from(matrix.memory.sram_kib) * KIB;
        let total = limits.val("internal_total")?;
        if total <= INTERNAL_MIN || total > sram - MARGIN {
            return Err(format!(
                "{name}: internal: measured {total} bytes, matrix SRAM {sram} bytes: \
                 needs more than {INTERNAL_MIN} and at most {}",
                sram - MARGIN
            ));
        }
        for caps in ["internal", "spiram"] {
            let largest = limits.val(&format!("{caps}_largest"))?;
            let ok = limits.val(&format!("{caps}_largest_ok"))?;
            let null = limits.val(&format!("{caps}_over_null"))?;
            if (largest > 0 && ok != 1) || null != 1 {
                return Err(format!(
                    "{name}: {caps}: malloc({largest}) {}, malloc(total + 1) {}",
                    if ok == 1 { "works" } else { "fails" },
                    if null == 1 { "NULL" } else { "not NULL" }
                ));
            }
        }
        let spiram = limits.val("spiram_total")?;
        if module.psram_mib == 0 {
            if spiram != 0 {
                return Err(format!(
                    "{name}: psram: measured {spiram} bytes, matrix none"
                ));
            }
            return Ok(Psram::NotPresent);
        }
        let map = mappable(matrix, module);
        if spiram < map - MARGIN || spiram > map {
            return Err(format!(
                "{name}: psram: measured {spiram} bytes, matrix {map} bytes \
                 (module {} MiB, chip maps {} MiB): needs {} to {map}",
                module.psram_mib,
                matrix.memory.psram_map_mib,
                map - MARGIN
            ));
        }
        if limits.val("spiram_largest")? < 1 {
            return Err(format!("{name}: psram: no free block"));
        }
        Ok(Psram::Pass)
    }

    /// The matrix of `chip` with `edit` applied to its text, loaded from a
    /// temporary file.
    pub fn edited_matrix(chip: Chip, edit: impl Fn(&str) -> String) -> Matrix {
        let dir = crate::temp_dir(&format!("memory-matrix-{}", chip.target));
        let path = dir.join(format!("{}.toml", chip.target));
        let text = edit(matrix::builtin_text(chip.target).unwrap());
        std::fs::write(&path, text).unwrap();
        let matrix = matrix::load(&path);
        std::fs::remove_dir_all(&dir).unwrap();
        matrix.unwrap()
    }

    /// `text` with `from` replaced by `to` in the first `[[module]]` named
    /// `module`.
    pub fn edit_module(text: &str, module: &str, from: &str, to: &str) -> String {
        let at = text.find(&format!("name = \"{module}\"\n")).unwrap();
        let (head, tail) = text.split_at(at);
        let end = tail.find("[[module]]").unwrap_or(tail.len());
        let (entry, rest) = tail.split_at(end);
        assert!(entry.contains(from), "{entry}");
        format!("{head}{}{rest}", entry.replacen(from, to, 1))
    }

    // ------------------------------------------------- random NVS model

    fn xorshift(state: &mut u32) -> u32 {
        *state ^= *state << 13;
        *state ^= *state >> 17;
        *state ^= *state << 5;
        *state
    }

    fn fold(digest: u32, kind: u8, key: u8, value: u32) -> u32 {
        let [a, b, c, d] = value.to_le_bytes();
        fnv(digest, &[kind, key, a, b, c, d])
    }

    /// What `rand <seed> <n>` then `rand_dump` must print on an empty NVS:
    /// sequence digest, sets, gets, erases, dump digest.
    pub fn rand_model(seed: u32, n: u32) -> (u32, i64, i64, i64, u32) {
        let mut state = if seed == 0 { 1 } else { seed };
        let mut keys: [Option<u32>; 16] = [None; 16];
        let (mut digest, mut sets, mut gets, mut erases) = (FNV_START, 0, 0, 0);
        for _ in 0..n {
            let r = xorshift(&mut state);
            let key = (r % 16) as u8;
            let slot = &mut keys[usize::from(key)];
            match (r >> 8) % 4 {
                0 | 1 => {
                    let value = xorshift(&mut state);
                    *slot = Some(value);
                    digest = fold(digest, 1, key, value);
                    sets += 1;
                }
                2 => {
                    digest = match slot {
                        Some(value) => fold(digest, 2, key, *value),
                        None => fold(digest, 3, key, 0),
                    };
                    gets += 1;
                }
                _ => {
                    digest = match slot.take() {
                        Some(_) => fold(digest, 4, key, 0),
                        None => fold(digest, 5, key, 0),
                    };
                    erases += 1;
                }
            }
        }
        let dump = (0..16u8).fold(FNV_START, |digest, key| match keys[usize::from(key)] {
            Some(value) => fold(digest, 2, key, value),
            None => fold(digest, 3, key, 0),
        });
        (digest, sets, gets, erases, dump)
    }

    /// Seed of this run: `LOHUWIKA_EMU_MATRIX_SEED` or [`SEED`]; printed.
    pub fn seed() -> u32 {
        let seed = std::env::var("LOHUWIKA_EMU_MATRIX_SEED").map_or(SEED, |text| {
            text.parse::<u32>()
                .ok()
                .filter(|s| (1..=i32::MAX as u32).contains(s))
                .unwrap_or_else(|| {
                    panic!("LOHUWIKA_EMU_MATRIX_SEED '{text}': expected 1 to 2147483647")
                })
        });
        println!("memory matrix seed {seed}");
        seed
    }

    /// One random run on a fresh NVS: sequence, dump, EN reset, dump again.
    /// Returns the sequence digest; fails unless the firmware agrees with
    /// [`rand_model`].
    pub fn rand_run(chip: Chip, seed: u32) -> u32 {
        let (want, sets, gets, erases, dump) = rand_model(seed, RAND_OPS);
        let mut run = Run::boot(chip, firmware(chip, None), &[]);
        command(&mut run, "nvs_erase", 500 * MS);
        let text = command(&mut run, &format!("rand {seed} {RAND_OPS}"), 30_000 * MS);
        let got = vals(&text);
        let first = command(&mut run, "rand_dump", 1_000 * MS);
        reset(&mut run);
        let second = command(&mut run, "rand_dump", 1_000 * MS);
        finish(run);
        let target = chip.target;
        assert_eq!(got["rand_seed"], i64::from(seed), "{target}");
        assert_eq!(got["rand_errors"], 0, "{target}: {text}");
        assert_eq!(
            (got["rand_sets"], got["rand_gets"], got["rand_erases"]),
            (sets, gets, erases),
            "{target}: seed {seed}"
        );
        assert_eq!(digest(got["rand_digest"]), want, "{target}: seed {seed}");
        for (when, text) in [("before reset", first), ("after reset", second)] {
            let v = vals(&text);
            assert_eq!(v["dump_errors"], 0, "{target}: {when}");
            assert_eq!(
                digest(v["dump_digest"]),
                dump,
                "{target}: seed {seed}, dump {when}"
            );
        }
        want
    }

    /// `VAL` lines of `text` after the NVS start: partition and entries as
    /// in the matrix.
    pub fn check_nvs_layout(matrix: &Matrix, text: &str) {
        let v = vals(text);
        let storage = &matrix.storage;
        assert_eq!(storage.kind, "nvs-flash");
        assert!(!storage.eeprom);
        assert_eq!(v["nvs_init"], 0, "{text}");
        assert_eq!(
            v["nvs_partition_size"],
            i64::from(storage.default_partition_bytes),
            "{text}"
        );
        let pages = storage.default_partition_bytes / storage.sector_bytes;
        assert_eq!(
            v["nvs_total_entries"],
            i64::from(pages * storage.entries_per_page),
            "{text}"
        );
    }

    pub fn module_names(matrix: &Matrix) -> Vec<&ModuleEntry> {
        matrix.modules.iter().collect()
    }
}

#[cfg(target_os = "linux")]
mod model {
    use super::host::*;

    #[test]
    fn host_pattern_and_model_are_fixed() {
        // The firmware computes the same; fixed values guard the model.
        assert_eq!(pattern(0), 0xA5);
        assert_eq!(pattern(0x3FC9_0000), 0xA5 ^ 0x3F ^ 0xC9);
        assert_eq!(fnv(FNV_START, b""), 0x811C_9DC5);
        assert_eq!(fnv(FNV_START, b"a"), 0xE40C_292C);
        let (a, sets, gets, erases, _) = rand_model(SEED, RAND_OPS);
        assert_eq!(sets + gets + erases, i64::from(RAND_OPS));
        assert!(sets > 0 && gets > 0 && erases > 0);
        // Negative: another seed gives another sequence.
        assert_ne!(rand_model(SEED + 1, RAND_OPS).0, a);
        assert_eq!(rand_model(SEED, RAND_OPS).0, a);
    }
}

#[cfg(target_os = "linux")]
mod speed_medium {
    use super::host::*;
    use crate::validation_runtime::run::{ESP32, ESP32S3, MS, Run, vals};

    // ------------------------------------------------- R3 NVS and reset

    #[test]
    fn nvs_survives_reset() {
        // Real chip: NVS lives in flash; an EN reset (or power cycle) keeps
        // it. A 6000 byte blob is longer than one 4 KiB page, so NVS writes
        // it in chunks over two pages: the write crosses a sector.
        for chip in chips() {
            let matrix = matrix(chip);
            assert!(BIG_BYTES > matrix.storage.sector_bytes as usize);
            let big = i64::from(fnv(FNV_START, &blob(1, BIG_BYTES)) as i32);
            let mut run = Run::boot(chip, firmware(chip, None), &[]);
            command(&mut run, "nvs_erase", 500 * MS);
            let put = command(&mut run, "nvs_put", 2_000 * MS);
            check_nvs_layout(&matrix, &put);
            let v = vals(&put);
            for key in ["put_word", "put_big", "put_commit"] {
                assert_eq!(v[key], 0, "{}: {key}\n{put}", chip.target);
            }
            assert_eq!(v["put_big_digest"], big, "{}", chip.target);
            let before = vals(&command(&mut run, "nvs_get", 1_000 * MS));
            reset(&mut run);
            let after_text = command(&mut run, "nvs_get", 1_000 * MS);
            let after = vals(&after_text);
            finish(run);
            for (when, v) in [("before reset", before), ("after reset", after)] {
                assert_eq!(v["get_word_err"], 0, "{}: {when}", chip.target);
                assert_eq!(v["get_word"], WORD, "{}: {when}", chip.target);
                assert_eq!(v["get_big_err"], 0, "{}: {when}", chip.target);
                assert_eq!(v["get_big_len"], BIG_BYTES as i64, "{}", chip.target);
                assert_eq!(v["get_big_digest"], big, "{}: {when}", chip.target);
            }
        }
    }

    #[test]
    fn nvs_detects_lost_key() {
        // Negative. The partition erased between the runs: after the reset
        // both keys are gone, nvs_get reports ESP_ERR_NVS_NOT_FOUND
        // (0x1102), exactly that.
        for chip in chips() {
            let mut run = Run::boot(chip, firmware(chip, None), &[]);
            command(&mut run, "nvs_erase", 500 * MS);
            let put = vals(&command(&mut run, "nvs_put", 2_000 * MS));
            assert_eq!(put["put_commit"], 0, "{}", chip.target);
            let erase = vals(&command(&mut run, "nvs_erase", 500 * MS));
            assert_eq!(erase["nvs_erase"], 0, "{}", chip.target);
            reset(&mut run);
            let text = command(&mut run, "nvs_get", 1_000 * MS);
            finish(run);
            let v = vals(&text);
            assert_eq!(v["nvs_open"], 0, "{text}");
            assert_eq!(v["get_word_err"], NVS_NOT_FOUND, "{}: {text}", chip.target);
            assert_eq!(v["get_big_err"], NVS_NOT_FOUND, "{}: {text}", chip.target);
            assert!(!v.contains_key("get_word"), "{text}");
        }
    }

    // ------------------------------------------------- R5 random sequence

    #[test]
    fn nvs_random_sequence_repeats_with_its_seed() {
        // Same seed twice: same sequence, every result as the host model.
        let seed = seed();
        for chip in chips() {
            let a = rand_run(chip, seed);
            let b = rand_run(chip, seed);
            assert_eq!(a, b, "{}: seed {seed}", chip.target);
        }
    }

    #[test]
    fn nvs_random_sequence_changes_with_the_seed() {
        // Negative: another seed gives another sequence; it passes too.
        let seed = seed();
        let other = if seed == i32::MAX as u32 { 1 } else { seed + 1 };
        for chip in chips() {
            let a = rand_model(seed, RAND_OPS).0;
            let b = rand_run(chip, other);
            assert_ne!(a, b, "{}: seeds {seed}, {other}", chip.target);
        }
    }

    // ------------------------------- R1, R2 negative (one module per chip)

    #[test]
    fn boundaries_detect_wrong_pattern() {
        // Negative: one byte flipped in the host copy fails with module,
        // region and address.
        for (chip, name) in [
            (ESP32S3, "esp32-s3-wroom-1-n8r2"),
            (ESP32, "esp32-wroom-32e-n4r2"),
        ] {
            let matrix = matrix(chip);
            let module = matrix.module(name).unwrap();
            let limits = limits(chip, module);
            assert_eq!(check_boundaries(&matrix, module, &limits), Ok(Psram::Pass));
            for region in ["internal", "psram", "flash", "flash_end"] {
                let mut bad = limits.clone();
                let line = bad.mem.iter_mut().rev().find(|m| m.0 == region).unwrap();
                line.2 ^= 0x10;
                let (addr, byte) = (line.1, line.2);
                assert_eq!(
                    check_boundaries(&matrix, module, &bad),
                    Err(format!(
                        "{name}: {region}: byte 0x{byte:02x} at 0x{addr:08x}, written 0x{:02x}",
                        pattern(addr)
                    ))
                );
            }
            // Negative (edge case): a module without PSRAM in the matrix is
            // "not present", never a pass; measured data without PSRAM on a
            // module with PSRAM fails.
            let none = matrix.modules.iter().find(|m| m.psram_mib == 0).unwrap();
            let absent = limits_without_psram(&limits);
            assert_eq!(
                check_boundaries(&matrix, module, &absent),
                Err(format!("{name}: psram: matrix 2 MiB, firmware found none"))
            );
            assert_eq!(
                check_heap(&matrix, module, &absent),
                Err(format!(
                    "{name}: psram: measured 0 bytes, matrix {} bytes (module 2 MiB, chip maps {} MiB): needs {} to {}",
                    2 * MIB,
                    matrix.memory.psram_map_mib,
                    2 * MIB - MARGIN,
                    2 * MIB
                ))
            );
            let mut on_none = absent.clone();
            on_none.module = none.name.clone();
            let flash_end = i64::from(none.flash_mib) * MIB - 1;
            on_none.vals.insert("flash_physical".into(), flash_end + 1);
            for m in on_none.mem.iter_mut().filter(|m| m.0 == "flash_end") {
                m.1 = flash_end as u32;
                m.2 = pattern(m.1);
            }
            assert_eq!(
                check_boundaries(&matrix, none, &on_none),
                Ok(Psram::NotPresent)
            );
            assert_eq!(check_heap(&matrix, none, &on_none), Ok(Psram::NotPresent));
        }
    }

    /// `limits` as a run that found no PSRAM.
    fn limits_without_psram(limits: &Limits) -> Limits {
        let mut absent = limits.clone();
        absent.mem.retain(|m| m.0 != "psram");
        for key in [
            "spiram_total",
            "spiram_free",
            "spiram_largest",
            "spiram_largest_ok",
        ] {
            absent.vals.insert(key.into(), 0);
        }
        absent.vals.remove("psram_pieces");
        absent.vals.remove("psram_bytes");
        absent
    }

    #[test]
    fn heap_limit_detects_a_wrong_matrix() {
        // Negative: measured sizes against a temporary matrix with the SRAM
        // halved, and one with the PSRAM of esp32-s3-wroom-1-n8r2 doubled.
        let name = "esp32-s3-wroom-1-n8r2";
        let real = matrix(ESP32S3);
        let limits = limits(ESP32S3, real.module(name).unwrap());
        assert_eq!(
            check_heap(&real, real.module(name).unwrap(), &limits),
            Ok(Psram::Pass)
        );
        let total = limits.val("internal_total").unwrap();
        let half = edited_matrix(ESP32S3, |text| {
            text.replacen("sram_kib = 512", "sram_kib = 256", 1)
        });
        assert_eq!(half.memory.sram_kib, 256);
        assert_eq!(
            check_heap(&half, half.module(name).unwrap(), &limits),
            Err(format!(
                "{name}: internal: measured {total} bytes, matrix SRAM 262144 bytes: \
                 needs more than 204800 and at most 196608"
            ))
        );
        let spiram = limits.val("spiram_total").unwrap();
        let double = edited_matrix(ESP32S3, |text| {
            edit_module(text, name, "psram_mib = 2", "psram_mib = 4")
        });
        assert_eq!(
            check_heap(&double, double.module(name).unwrap(), &limits),
            Err(format!(
                "{name}: psram: measured {spiram} bytes, matrix 4194304 bytes \
                 (module 4 MiB, chip maps 32 MiB): needs 4128768 to 4194304"
            ))
        );
    }
}

/// R1, R2 on every module of the matrix (20 boots per test); R4 (ESP32
/// NVS flash work is slow on the host).
#[cfg(target_os = "linux")]
mod speed_slow {
    use super::host::*;
    use crate::validation_runtime::run::{MS, Run, vals};

    // -------------------------------------------------------- R4 NVS full

    #[test]
    fn nvs_full() {
        // Real chip: NVS keeps one page free for its garbage collection; a
        // write that does not fit returns ESP_ERR_NVS_NOT_ENOUGH_SPACE
        // (0x1105). The keys written before read back equal, the failed key
        // does not exist (not half written), also after a reset.
        for chip in chips() {
            let matrix = matrix(chip);
            let storage = &matrix.storage;
            let mut run = Run::boot(chip, firmware(chip, None), &[]);
            command(&mut run, "nvs_erase", 500 * MS);
            let text = command(&mut run, "nvs_fill", 60_000 * MS);
            check_nvs_layout(&matrix, &text);
            let v = vals(&text);
            let count = v["fill_count"];
            let want = (0..count).fold(FNV_START, |d, i| fnv(d, &blob(i + 2, FILL_BYTES)));
            println!(
                "{}: {count} blobs of {FILL_BYTES} bytes, {v:?}",
                chip.target
            );
            assert_eq!(v["fill_err"], NVS_NOT_ENOUGH_SPACE, "{}", chip.target);
            // A 64 byte blob takes 4 entries of 32 bytes (index, data
            // header, 2 data); one page stays free.
            let pages = storage.default_partition_bytes / storage.sector_bytes;
            let usable = i64::from((pages - 1) * storage.entries_per_page);
            assert!(
                count * 4 <= usable && count * 4 > usable - 2 * i64::from(storage.entries_per_page),
                "{}: {count} blobs, {usable} entries",
                chip.target
            );
            assert_eq!(v["fill_bad"], 0, "{}", chip.target);
            assert_eq!(digest(v["fill_digest"]), want, "{}", chip.target);
            assert_eq!(v["fill_next_err"], NVS_NOT_FOUND, "{}", chip.target);
            // Negative: no crash, no lost key after a reset.
            reset(&mut run);
            let check = vals(&command(
                &mut run,
                &format!("nvs_check {count}"),
                30_000 * MS,
            ));
            let text = run.text();
            finish(run);
            assert!(!text.contains("Guru Meditation"), "{text}");
            assert_eq!(check["check_bad"], 0, "{}", chip.target);
            assert_eq!(digest(check["check_digest"]), want, "{}", chip.target);
            assert_eq!(check["check_next_err"], NVS_NOT_FOUND, "{}", chip.target);
        }
    }

    fn summary(chip: &str, results: &[(String, Psram)]) -> (usize, usize) {
        let pass = results.iter().filter(|r| r.1 == Psram::Pass).count();
        let absent = results.len() - pass;
        println!(
            "memory: {chip}: {} modules, psram {pass} pass, {absent} not present",
            results.len()
        );
        (pass, absent)
    }

    #[test]
    fn boundaries() {
        // R1: first and last byte of the internal heap, the PSRAM, the
        // data partition "memtest" and the module flash hold the pattern.
        for chip in chips() {
            let matrix = matrix(chip);
            let mut results = Vec::new();
            for module in module_names(&matrix) {
                let limits = limits(chip, module);
                match check_boundaries(&matrix, module, &limits) {
                    Ok(psram) => results.push((module.name.clone(), psram)),
                    Err(error) => panic!("{error}\n{limits:?}"),
                }
            }
            let (pass, absent) = summary(chip.target, &results);
            let without = matrix.modules.iter().filter(|m| m.psram_mib == 0).count();
            assert_eq!(absent, without, "{}", chip.target);
            assert_eq!(pass + absent, matrix.modules.len());
        }
    }

    #[test]
    fn heap_limit() {
        // R2: totals inside the bounds of the matrix on every module.
        for chip in chips() {
            let matrix = matrix(chip);
            let mut results = Vec::new();
            for module in module_names(&matrix) {
                let limits = limits(chip, module);
                println!("{}: {:?}", module.name, limits.vals);
                match check_heap(&matrix, module, &limits) {
                    Ok(psram) => results.push((module.name.clone(), psram)),
                    Err(error) => panic!("{error}"),
                }
            }
            let (_, absent) = summary(chip.target, &results);
            let without = matrix.modules.iter().filter(|m| m.psram_mib == 0).count();
            assert_eq!(absent, without, "{}", chip.target);
        }
    }
}
