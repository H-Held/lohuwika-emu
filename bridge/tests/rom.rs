// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! emu#018 R10: ESP32-S3 ROM from `ESP32S3_ROM_PATH`, the QEMU build, the
//! cache or a download, always checked against the pinned SHA-256; emu#043:
//! the two ESP32 images the same way (`ESP32_ROM_PATH`,
//! `ESP32_ROM_APP_PATH`). Test bytes and their hash stand in for the ROMs
//! (they are not redistributable).

// clippy.toml covers only test functions, not their helpers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use lohuwika_emu_bridge::Error;
use lohuwika_emu_bridge::rom::{
    ESP32_ROMS, ESP32S3_ROM, Lookup, ROM_NAME, ROM_URL, Rom, RomSource, find, rom_dir, sha256_hex,
};

const BYTES: &[u8] = b"fake ESP32-S3 ROM for tests\n";

fn sha() -> String {
    sha256_hex(BYTES)
}

fn temp(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lohuwika-emu-rom-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn text(result: Result<PathBuf, Error>) -> String {
    match result {
        Err(error) => {
            assert_eq!(error.code(), "EMU028");
            error.to_string()
        }
        Ok(dir) => panic!("expected EMU028, got {}", dir.display()),
    }
}

/// Files in `dir` (none if it does not exist).
fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn sha256_known_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        sha256_hex(&vec![b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn env_file_is_checked_and_copied_into_the_cache() {
    let dir = temp("env");
    let rom = dir.join("my-rom.bin");
    fs::write(&rom, BYTES).unwrap();
    let cache = dir.join("cache");
    let sha = sha();
    let source = RomSource {
        env: Some(rom.clone()),
        build_dir: None,
        cache: Some(cache.clone()),
        sha256: &sha,
        download: &|_| panic!("no download with ESP32S3_ROM_PATH"),
    };
    let got = rom_dir(&source).unwrap();
    assert_eq!(got, cache.join("rom"));
    assert_eq!(fs::read(got.join(ROM_NAME)).unwrap(), BYTES);
    assert_eq!(files(&got), [ROM_NAME]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn env_file_with_another_hash_is_rejected_and_nothing_is_copied() {
    let dir = temp("envbad");
    let rom = dir.join("my-rom.bin");
    fs::write(&rom, b"other").unwrap();
    let cache = dir.join("cache");
    let sha = sha();
    let source = RomSource {
        env: Some(rom.clone()),
        build_dir: None,
        cache: Some(cache.clone()),
        sha256: &sha,
        download: &|_| panic!("no download"),
    };
    assert_eq!(
        text(rom_dir(&source)),
        format!(
            "ESP32-S3 ROM '{ROM_NAME}' not available: '{}' has SHA-256 {}, expected {sha}; \
             copy it to '{}' or set ESP32S3_ROM_PATH",
            rom.display(),
            sha256_hex(b"other"),
            cache.join("rom").display()
        )
    );
    assert!(!cache.exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn build_rom_is_used_without_download() {
    let dir = temp("build");
    fs::write(dir.join(ROM_NAME), BYTES).unwrap();
    let sha = sha();
    let source = RomSource {
        env: None,
        build_dir: Some(dir.clone()),
        cache: Some(dir.join("cache")),
        sha256: &sha,
        download: &|_| panic!("no download"),
    };
    assert_eq!(rom_dir(&source).unwrap(), dir);
    assert!(!dir.join("cache").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn download_goes_into_the_cache_once() {
    let dir = temp("dl");
    let cache = dir.join("cache");
    let sha = sha();
    let calls = Cell::new(0);
    let download = |file: &Path| {
        calls.set(calls.get() + 1);
        fs::write(file, BYTES).map_err(|e| e.to_string())
    };
    let source = RomSource {
        env: None,
        // QEMU build of a package: folder without the ROM.
        build_dir: Some(dir.join("share")),
        cache: Some(cache.clone()),
        sha256: &sha,
        download: &download,
    };
    assert_eq!(rom_dir(&source).unwrap(), cache.join("rom"));
    assert_eq!(rom_dir(&source).unwrap(), cache.join("rom"));
    assert_eq!(calls.get(), 1, "second start uses the cache");
    assert_eq!(files(&cache.join("rom")), [ROM_NAME]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn wrong_download_leaves_nothing() {
    let dir = temp("dlbad");
    let cache = dir.join("cache");
    let sha = sha();
    let download = |file: &Path| fs::write(file, b"broken").map_err(|e| e.to_string());
    let source = RomSource {
        env: None,
        build_dir: None,
        cache: Some(cache.clone()),
        sha256: &sha,
        download: &download,
    };
    assert_eq!(
        text(rom_dir(&source)),
        format!(
            "ESP32-S3 ROM '{ROM_NAME}' not available: download from {ROM_URL} has SHA-256 {}, \
             expected {sha}; copy it to '{}' or set ESP32S3_ROM_PATH",
            sha256_hex(b"broken"),
            cache.join("rom").display()
        )
    );
    assert_eq!(files(&cache.join("rom")), Vec::<String>::new());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn network_error_is_named_and_leaves_nothing() {
    let dir = temp("net");
    let cache = dir.join("cache");
    let sha = sha();
    let download = |file: &Path| {
        // Interrupted: part written, then an error.
        fs::write(file, b"par").unwrap();
        Err("Could not resolve host: raw.githubusercontent.com".to_string())
    };
    let source = RomSource {
        env: None,
        build_dir: None,
        cache: Some(cache.clone()),
        sha256: &sha,
        download: &download,
    };
    assert_eq!(
        text(rom_dir(&source)),
        format!(
            "ESP32-S3 ROM '{ROM_NAME}' not available: download from {ROM_URL} failed: \
             Could not resolve host: raw.githubusercontent.com; copy it to '{}' or set \
             ESP32S3_ROM_PATH",
            cache.join("rom").display()
        )
    );
    assert_eq!(files(&cache.join("rom")), Vec::<String>::new());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn no_cache_folder_names_the_variable() {
    let sha = sha();
    let source = RomSource {
        env: None,
        build_dir: None,
        cache: None,
        sha256: &sha,
        download: &|_| panic!("no download"),
    };
    assert_eq!(
        text(rom_dir(&source)),
        format!(
            "ESP32-S3 ROM '{ROM_NAME}' not available: no cache folder (HOME or LOCALAPPDATA \
             unset); set ESP32S3_ROM_PATH"
        )
    );
}

#[test]
fn parallel_starts_end_with_one_complete_rom() {
    let dir = temp("par");
    let cache = dir.join("cache");
    let sha = sha();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                let download = |file: &Path| {
                    // Slow writer: two halves.
                    fs::write(file, &BYTES[..10]).map_err(|e| e.to_string())?;
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    fs::write(file, BYTES).map_err(|e| e.to_string())
                };
                let source = RomSource {
                    env: None,
                    build_dir: None,
                    cache: Some(cache.clone()),
                    sha256: &sha,
                    download: &download,
                };
                rom_dir(&source).unwrap();
            });
        }
    });
    assert_eq!(files(&cache.join("rom")), [ROM_NAME]);
    assert_eq!(fs::read(cache.join("rom").join(ROM_NAME)).unwrap(), BYTES);
    fs::remove_dir_all(&dir).unwrap();
}

// ------------------------------------------------- ESP32 (emu#043 R1)

const PRO: &[u8] = b"fake ESP32 PRO ROM for tests\n";
const APP: &[u8] = b"fake ESP32 APP ROM for tests\n";

static PRO_SHA: LazyLock<String> = LazyLock::new(|| sha256_hex(PRO));
static APP_SHA: LazyLock<String> = LazyLock::new(|| sha256_hex(APP));

/// The two ESP32 images with the hashes of the test bytes.
fn fakes() -> [Rom<'static>; 2] {
    [
        Rom {
            sha256: PRO_SHA.as_str(),
            ..ESP32_ROMS[0]
        },
        Rom {
            sha256: APP_SHA.as_str(),
            ..ESP32_ROMS[1]
        },
    ]
}

fn no_download(_: &Path) -> Result<(), String> {
    panic!("no download")
}

#[test]
fn esp32_roms_pin_the_files_of_the_fetch_script() {
    // Same URL and SHA-256 as scripts/fetch-esp32-rom.sh, the dev source.
    let script = include_str!("../../scripts/fetch-esp32-rom.sh");
    let value = |key: &str| {
        script
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{key}=")))
            .unwrap()
    };
    let base = value("ROM_BASE");
    assert_eq!(ESP32_ROMS[0].sha256, value("ROM_SHA"));
    assert_eq!(ESP32_ROMS[1].sha256, value("ROM_APP_SHA"));
    for rom in ESP32_ROMS {
        assert_eq!(rom.url, format!("{base}/{}", rom.name));
        assert!(
            script.contains(&format!("\"$d/{}\"", rom.name)),
            "{}",
            rom.name
        );
        assert_eq!(rom.chip, "ESP32");
    }
    assert_eq!(
        ESP32_ROMS.map(|rom| (rom.name, rom.env)),
        [
            ("esp32-v3-rom.bin", "ESP32_ROM_PATH"),
            ("esp32-v3-rom-app.bin", "ESP32_ROM_APP_PATH"),
        ]
    );
    // The ESP32-S3 entry is the one of emu#018.
    assert_eq!(
        (ESP32S3_ROM.name, ESP32S3_ROM.env, ESP32S3_ROM.url),
        (ROM_NAME, "ESP32S3_ROM_PATH", ROM_URL)
    );
}

#[test]
fn esp32_roms_from_both_variables_go_into_the_cache() {
    let dir = temp("e32env");
    let cache = dir.join("cache");
    let [pro, app] = fakes();
    fs::write(dir.join("p.bin"), PRO).unwrap();
    fs::write(dir.join("a.bin"), APP).unwrap();
    // A wrong image in the development folder is not read: the variable wins.
    fs::create_dir_all(dir.join("dev")).unwrap();
    fs::write(dir.join("dev").join(pro.name), b"other").unwrap();
    for (rom, file) in [(&pro, "p.bin"), (&app, "a.bin")] {
        let got = find(
            rom,
            &Lookup {
                env: Some(dir.join(file)),
                build_dir: Some(dir.join("dev")),
                cache: Some(cache.clone()),
                download: &no_download,
            },
        )
        .unwrap();
        assert_eq!(got, cache.join("rom"));
    }
    let rom = cache.join("rom");
    assert_eq!(files(&rom), ["esp32-v3-rom-app.bin", "esp32-v3-rom.bin"]);
    assert_eq!(fs::read(rom.join("esp32-v3-rom.bin")).unwrap(), PRO);
    assert_eq!(fs::read(rom.join("esp32-v3-rom-app.bin")).unwrap(), APP);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn esp32_roms_from_the_cache_need_no_download() {
    let dir = temp("e32cache");
    let cache = dir.join("cache");
    fs::create_dir_all(cache.join("rom")).unwrap();
    fs::write(cache.join("rom/esp32-v3-rom.bin"), PRO).unwrap();
    fs::write(cache.join("rom/esp32-v3-rom-app.bin"), APP).unwrap();
    for rom in &fakes() {
        let got = find(
            rom,
            &Lookup {
                env: None,
                // Package: no development folder with the images.
                build_dir: Some(dir.join("emulators/esp32/rom")),
                cache: Some(cache.clone()),
                download: &no_download,
            },
        )
        .unwrap();
        assert_eq!(got, cache.join("rom"));
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn esp32_roms_from_the_fetch_folder_need_no_cache() {
    let dir = temp("e32dev");
    let dev = dir.join("downloads/esp32/rom");
    fs::create_dir_all(&dev).unwrap();
    fs::write(dev.join("esp32-v3-rom.bin"), PRO).unwrap();
    fs::write(dev.join("esp32-v3-rom-app.bin"), APP).unwrap();
    for rom in &fakes() {
        let got = find(
            rom,
            &Lookup {
                env: None,
                build_dir: Some(dev.clone()),
                cache: Some(dir.join("cache")),
                download: &no_download,
            },
        )
        .unwrap();
        assert_eq!(got, dev);
    }
    assert!(!dir.join("cache").exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn esp32_roms_are_downloaded_into_the_cache_once() {
    let dir = temp("e32dl");
    let cache = dir.join("cache");
    let calls = Cell::new(0);
    for _ in 0..2 {
        for (rom, bytes) in fakes().iter().zip([PRO, APP]) {
            let download = |file: &Path| {
                calls.set(calls.get() + 1);
                fs::write(file, bytes).map_err(|e| e.to_string())
            };
            let got = find(
                rom,
                &Lookup {
                    env: None,
                    build_dir: None,
                    cache: Some(cache.clone()),
                    download: &download,
                },
            )
            .unwrap();
            assert_eq!(got, cache.join("rom"));
        }
    }
    assert_eq!(calls.get(), 2, "one download per image, then the cache");
    let rom = cache.join("rom");
    assert_eq!(files(&rom), ["esp32-v3-rom-app.bin", "esp32-v3-rom.bin"]);
    assert_eq!(fs::read(rom.join("esp32-v3-rom.bin")).unwrap(), PRO);
    assert_eq!(fs::read(rom.join("esp32-v3-rom-app.bin")).unwrap(), APP);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn esp32_rom_fails_with_a_wrong_hash_by_variable() {
    let dir = temp("e32envbad");
    let cache = dir.join("cache");
    let [_, app] = fakes();
    // APP image with one byte changed.
    let mut bytes = APP.to_vec();
    bytes[0] ^= 1;
    let file = dir.join("a.bin");
    fs::write(&file, &bytes).unwrap();
    let result = find(
        &app,
        &Lookup {
            env: Some(file.clone()),
            build_dir: None,
            cache: Some(cache.clone()),
            download: &no_download,
        },
    );
    assert_eq!(
        text(result),
        format!(
            "ESP32 ROM 'esp32-v3-rom-app.bin' not available: '{}' has SHA-256 {}, expected {}; \
             copy it to '{}' or set ESP32_ROM_APP_PATH",
            file.display(),
            sha256_hex(&bytes),
            sha256_hex(APP),
            cache.join("rom").display()
        )
    );
    assert!(!cache.exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn esp32_rom_fails_with_a_missing_variable_file() {
    let dir = temp("e32envmissing");
    let cache = dir.join("cache");
    let [pro, _] = fakes();
    let missing = dir.join("nonexistent");
    let message = text(find(
        &pro,
        &Lookup {
            env: Some(missing.clone()),
            build_dir: None,
            cache: Some(cache.clone()),
            download: &no_download,
        },
    ));
    let head = format!(
        "ESP32 ROM 'esp32-v3-rom.bin' not available: ESP32_ROM_PATH '{}': ",
        missing.display()
    );
    let tail = format!(
        "; copy it to '{}' or set ESP32_ROM_PATH",
        cache.join("rom").display()
    );
    assert!(
        message.starts_with(&head) && message.ends_with(&tail),
        "{message}"
    );
    assert!(!cache.exists());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn esp32_rom_fails_with_a_wrong_hash_by_download() {
    let dir = temp("e32dlbad");
    let cache = dir.join("cache");
    let [pro, _] = fakes();
    let download = |file: &Path| fs::write(file, b"broken").map_err(|e| e.to_string());
    let result = find(
        &pro,
        &Lookup {
            env: None,
            build_dir: None,
            cache: Some(cache.clone()),
            download: &download,
        },
    );
    assert_eq!(
        text(result),
        format!(
            "ESP32 ROM 'esp32-v3-rom.bin' not available: download from {} has SHA-256 {}, \
             expected {}; copy it to '{}' or set ESP32_ROM_PATH",
            ESP32_ROMS[0].url,
            sha256_hex(b"broken"),
            sha256_hex(PRO),
            cache.join("rom").display()
        )
    );
    assert_eq!(files(&cache.join("rom")), Vec::<String>::new());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn esp32_rom_fails_with_a_download_error() {
    let dir = temp("e32net");
    let cache = dir.join("cache");
    let [_, app] = fakes();
    let download = |file: &Path| {
        fs::write(file, b"par").unwrap();
        Err("Could not resolve host: raw.githubusercontent.com".to_string())
    };
    let result = find(
        &app,
        &Lookup {
            env: None,
            build_dir: None,
            cache: Some(cache.clone()),
            download: &download,
        },
    );
    assert_eq!(
        text(result),
        format!(
            "ESP32 ROM 'esp32-v3-rom-app.bin' not available: download from {} failed: \
             Could not resolve host: raw.githubusercontent.com; copy it to '{}' or set \
             ESP32_ROM_APP_PATH",
            ESP32_ROMS[1].url,
            cache.join("rom").display()
        )
    );
    assert_eq!(files(&cache.join("rom")), Vec::<String>::new());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn esp32_rom_fails_with_a_wrong_image_in_the_fetch_folder() {
    // A damaged fetch is reported, never replaced by a download.
    // TC-105-2: the expected cache folder is joined per part (`cache`,
    // `rom`) as `find` does; `"cache/rom"` failed on Windows (`\` there).
    let dir = temp("e32devbad");
    let dev = dir.join("dev");
    fs::create_dir_all(&dev).unwrap();
    fs::write(dev.join("esp32-v3-rom.bin"), b"").unwrap();
    let [pro, _] = fakes();
    let result = find(
        &pro,
        &Lookup {
            env: None,
            build_dir: Some(dev.clone()),
            cache: Some(dir.join("cache")),
            download: &no_download,
        },
    );
    assert_eq!(
        text(result),
        format!(
            "ESP32 ROM 'esp32-v3-rom.bin' not available: '{}' has SHA-256 {}, expected {}; \
             copy it to '{}' or set ESP32_ROM_PATH",
            dev.join("esp32-v3-rom.bin").display(),
            sha256_hex(b""),
            sha256_hex(PRO),
            dir.join("cache").join("rom").display()
        )
    );
    assert!(!dir.join("cache").exists());
    fs::remove_dir_all(&dir).unwrap();
}
