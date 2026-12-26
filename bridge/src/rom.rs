// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! ESP32 and ESP32-S3 ROM images (emu#018 R10, emu#043). Not shipped in the
//! package until their redistribution terms are settled (Henry, 2026-12-09).
//! Order per image: its variable (`ESP32S3_ROM_PATH`, `ESP32_ROM_PATH`,
//! `ESP32_ROM_APP_PATH`; checked, then copied into the cache), the
//! development folder (QEMU build `downloads/esp32/qemu/share/qemu/` or the
//! package; `downloads/esp32/rom/` of `scripts/fetch-esp32-rom.sh`), the
//! cache, a download into the cache. Every source is checked against the
//! pinned SHA-256.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::Error;

/// File name QEMU looks for in its data folders (`-L`).
pub const ROM_NAME: &str = "esp32s3_rev0_rom.bin";
/// Source: the QEMU tag that `scripts/build-qemu.sh` builds.
pub const ROM_URL: &str = "https://raw.githubusercontent.com/espressif/qemu/esp-develop-9.2.2-20261109/pc-bios/esp32s3_rev0_rom.bin";
/// SHA-256 of the ROM of that tag (393 216 bytes).
pub const ROM_SHA256: &str = "b5c7090cc22efce51c1323cef31ca96fcd673a5b1d1b1017e219d393f2659913";
/// Environment variable with a ROM file for offline use.
pub const ROM_ENV: &str = "ESP32S3_ROM_PATH";

/// One ROM image: what QEMU needs and where it comes from.
#[derive(Clone, Copy, Debug)]
pub struct Rom<'a> {
    /// Chip name in messages.
    pub chip: &'a str,
    /// File name QEMU looks for in its data folders (`-L`).
    pub name: &'a str,
    pub url: &'a str,
    pub sha256: &'a str,
    /// Environment variable with a file for offline use.
    pub env: &'a str,
}

/// ESP32-S3 ROM (emu#018 R10).
pub const ESP32S3_ROM: Rom<'static> = Rom {
    chip: "ESP32-S3",
    name: ROM_NAME,
    url: ROM_URL,
    sha256: ROM_SHA256,
    env: ROM_ENV,
};

/// ESP32 ROM images of the PRO and APP core (emu#043), with the URL and
/// SHA-256 of `scripts/fetch-esp32-rom.sh` (455 722 bytes each).
pub const ESP32_ROMS: [Rom<'static>; 2] = [
    Rom {
        chip: "ESP32",
        name: "esp32-v3-rom.bin",
        url: "https://raw.githubusercontent.com/espressif/qemu/esp-develop-9.2.2-20261109/pc-bios/esp32-v3-rom.bin",
        sha256: "9115bbcd03da9f54d3baca5ad94d588a43da54ed332347137ba3dc9010df258b",
        env: "ESP32_ROM_PATH",
    },
    Rom {
        chip: "ESP32",
        name: "esp32-v3-rom-app.bin",
        url: "https://raw.githubusercontent.com/espressif/qemu/esp-develop-9.2.2-20261109/pc-bios/esp32-v3-rom-app.bin",
        sha256: "6d3240e7cdb1ec9c1d683515e0a8578e9fb8ece3e7736cb9a996512c656e8442",
        env: "ESP32_ROM_APP_PATH",
    },
];

/// Where the ESP32-S3 ROM may come from and what it must be.
pub struct RomSource<'a> {
    /// `ESP32S3_ROM_PATH`, if set.
    pub env: Option<PathBuf>,
    /// Folder of the QEMU build with the ROM, if any.
    pub build_dir: Option<PathBuf>,
    /// Cache folder; the ROM is kept in `<cache>/rom/`.
    pub cache: Option<PathBuf>,
    pub sha256: &'a str,
    /// Downloads the ROM into the given file; `Err`: the reason.
    pub download: &'a dyn Fn(&Path) -> Result<(), String>,
}

/// Where one ROM image may come from; see [`find`].
pub struct Lookup<'a> {
    /// Value of the variable of the image, if set.
    pub env: Option<PathBuf>,
    /// Development folder with the image, if any.
    pub build_dir: Option<PathBuf>,
    /// Cache folder; images are kept in `<cache>/rom/`.
    pub cache: Option<PathBuf>,
    /// Downloads the image into the given file; `Err`: the reason.
    pub download: &'a dyn Fn(&Path) -> Result<(), String>,
}

/// Folder with a checked ESP32-S3 ROM, for QEMU's `-L`.
pub fn rom_dir(source: &RomSource<'_>) -> Result<PathBuf, Error> {
    let rom = Rom {
        sha256: source.sha256,
        ..ESP32S3_ROM
    };
    find(
        &rom,
        &Lookup {
            env: source.env.clone(),
            build_dir: source.build_dir.clone(),
            cache: source.cache.clone(),
            download: source.download,
        },
    )
}

/// Folder with a checked copy of `rom`, for QEMU's `-L`: the variable's file
/// (copied into the cache), the development folder, the cache, a download
/// into the cache. Error `EMU028` names the image, the cause and the way out.
pub fn find(rom: &Rom<'_>, source: &Lookup<'_>) -> Result<PathBuf, Error> {
    let Rom {
        chip,
        name,
        url,
        sha256,
        env,
    } = *rom;
    let cache_rom = source.cache.as_ref().map(|dir| dir.join("rom"));
    let manual = cache_rom.as_ref().map_or_else(
        || format!("set {env}"),
        |dir| format!("copy it to '{}' or set {env}", dir.display()),
    );
    let fail = |cause: String| Error::RomImage {
        text: format!("{chip} ROM '{name}' not available: {cause}; {manual}"),
    };
    let mismatch = |path: &Path, found: &str| {
        fail(format!(
            "'{}' has SHA-256 {found}, expected {sha256}",
            path.display()
        ))
    };
    // A failed install is fine when another start has put a checked image
    // there (Windows: rename onto a file that is being read fails).
    let settled = |dir: &Path, result: Result<(), String>| {
        result.or_else(|error| {
            if file_sha256(&dir.join(name)).is_ok_and(|found| found == sha256) {
                Ok(())
            } else {
                Err(error)
            }
        })
    };
    if let Some(file) = &source.env {
        let found = file_sha256(file)
            .map_err(|error| fail(format!("{env} '{}': {error}", file.display())))?;
        if found != sha256 {
            return Err(mismatch(file, &found));
        }
        let dir = cache_rom
            .ok_or_else(|| fail("no cache folder (HOME or LOCALAPPDATA unset)".to_string()))?;
        let result = install(&dir, name, |part| {
            fs::copy(file, part)
                .map(|_| ())
                .map_err(|error| error.to_string())
        });
        settled(&dir, result).map_err(fail)?;
        return Ok(dir);
    }
    if let Some(dir) = &source.build_dir {
        let file = dir.join(name);
        if let Ok(found) = file_sha256(&file) {
            return if found == sha256 {
                Ok(dir.clone())
            } else {
                Err(mismatch(&file, &found))
            };
        }
    }
    let dir = cache_rom
        .ok_or_else(|| fail("no cache folder (HOME or LOCALAPPDATA unset)".to_string()))?;
    if file_sha256(&dir.join(name)).is_ok_and(|found| found == sha256) {
        return Ok(dir);
    }
    let result = install(&dir, name, |part| {
        (source.download)(part).map_err(|error| format!("download from {url} failed: {error}"))?;
        let found = file_sha256(part).map_err(|error| error.to_string())?;
        if found == sha256 {
            Ok(())
        } else {
            Err(format!(
                "download from {url} has SHA-256 {found}, expected {sha256}"
            ))
        }
    });
    settled(&dir, result).map_err(fail)?;
    Ok(dir)
}

/// Fills a temporary file of this call with `fill`, then renames it to
/// `<dir>/<name>` (atomic: parallel starts end with one complete image). A
/// failure leaves no partial file.
fn install(
    dir: &Path,
    name: &str,
    fill: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|error| format!("'{}': {error}", dir.display()))?;
    // Unique per process and call: parallel starts never share a part file.
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let part = dir.join(format!(".{name}.{}.{n}.part", std::process::id()));
    let result = fill(&part).and_then(|()| {
        fs::rename(&part, dir.join(name)).map_err(|error| format!("'{}': {error}", dir.display()))
    });
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

/// Download of the ESP32-S3 ROM with the system `curl`.
pub fn curl_download(file: &Path) -> Result<(), String> {
    curl_download_from(ROM_URL, file)
}

/// Download of `url` into `file` with the system `curl` (Linux, macOS,
/// Windows 10 and later).
pub fn curl_download_from(url: &str, file: &Path) -> Result<(), String> {
    let output = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--output",
        ])
        .arg(file)
        .arg(url)
        .output()
        .map_err(|error| format!("curl: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let text = String::from_utf8_lossy(&output.stderr);
        Err(text
            .lines()
            .next()
            .unwrap_or("curl failed")
            .trim()
            .to_string())
    }
}

/// SHA-256 of a file as lowercase hex.
pub fn file_sha256(path: &Path) -> Result<String, String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|mut file| file.read_to_end(&mut bytes))
        .map_err(|error| error.to_string())?;
    Ok(sha256_hex(&bytes))
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// SHA-256 (FIPS 180-4) as lowercase hex.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bits.to_be_bytes());
    for block in message.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, word) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*word);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (value, add) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *value = value.wrapping_add(add);
        }
    }
    h.iter().map(|word| format!("{word:08x}")).collect()
}
