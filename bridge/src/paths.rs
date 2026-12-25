// SPDX-License-Identifier: GPL-2.0-or-later
// Copyright 2026 The LoHuWiKa Authors

//! Where the emulator programs are (emu#018 R7). Package layout first:
//! `<folder of lohuwika-emu>/emulators/<path below downloads/>`; else the
//! development layout `downloads/...` relative to the working directory
//! (repository root), as before. Error texts keep the `downloads/` path,
//! which names the fetch script.

use std::path::{Path, PathBuf};

/// Folder of the emulators in a package, next to the program.
pub const PACKAGE_DIR: &str = "emulators";

const DEV_PREFIX: &str = "downloads/";

/// `emulators` folder next to the running program, if the program path is known.
fn package_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(PACKAGE_DIR)))
}

/// Path of `dev` (a `downloads/...` path) in the package `package`, if it
/// exists there; else `dev` itself.
pub fn resolve_in(package: Option<&Path>, dev: &str) -> PathBuf {
    package
        .zip(dev.strip_prefix(DEV_PREFIX))
        .map(|(dir, rest)| dir.join(rest))
        .filter(|path| path.exists())
        .unwrap_or_else(|| PathBuf::from(dev))
}

/// Path of a `downloads/...` file or folder for this program.
pub fn resolve(dev: &str) -> PathBuf {
    resolve_in(package_dir().as_deref(), dev)
}

/// Path of a repository source file (`fpga/driver.cpp`) in the package
/// `package` (`<package>/<path>`), if it exists there; else `path` itself,
/// relative to the working directory (repository root).
pub fn resolve_source_in(package: Option<&Path>, path: &str) -> PathBuf {
    package
        .map(|dir| dir.join(path))
        .filter(|found| found.exists())
        .unwrap_or_else(|| PathBuf::from(path))
}

/// Path of a repository source file for this program (emu#018 R7: the RTL
/// driver is compiled at start, also from a package).
pub fn resolve_source(path: &str) -> PathBuf {
    resolve_source_in(package_dir().as_deref(), path)
}

/// `true` if `dev` was found in the package of this program.
pub fn in_package(dev: &str) -> bool {
    resolve(dev) != Path::new(dev)
}

/// Cache folder of lohuwika-emu for this user (emu#018 R10): Linux
/// `$XDG_CACHE_HOME/lohuwika-emu` (`~/.cache/lohuwika-emu` when unset), Windows
/// `%LOCALAPPDATA%\\lohuwika-emu\\cache`, macOS `~/Library/Caches/lohuwika-emu`.
pub fn cache_dir() -> Option<PathBuf> {
    let absolute = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    if cfg!(windows) {
        absolute("LOCALAPPDATA").map(|dir| dir.join("lohuwika-emu").join("cache"))
    } else if cfg!(target_os = "macos") {
        absolute("HOME").map(|home| home.join("Library/Caches/lohuwika-emu"))
    } else {
        absolute("XDG_CACHE_HOME")
            .map(|dir| dir.join("lohuwika-emu"))
            .or_else(|| absolute("HOME").map(|home| home.join(".cache/lohuwika-emu")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_path_wins_when_it_exists() {
        let dir = std::env::temp_dir().join(format!("lohuwika-emu-paths-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("simavr")).unwrap();
        std::fs::write(dir.join("simavr/lohuwika-emu-simavr"), "").unwrap();
        assert_eq!(
            resolve_in(Some(&dir), "downloads/simavr/lohuwika-emu-simavr"),
            dir.join("simavr/lohuwika-emu-simavr")
        );
        // Not in the package: development path, unchanged text.
        assert_eq!(
            resolve_in(Some(&dir), "downloads/renode/renode"),
            PathBuf::from("downloads/renode/renode")
        );
        assert_eq!(
            resolve_in(None, "downloads/simavr/lohuwika-emu-simavr"),
            PathBuf::from("downloads/simavr/lohuwika-emu-simavr")
        );
        // Only `downloads/` paths are looked up in the package.
        assert_eq!(resolve_in(Some(&dir), "other/x"), PathBuf::from("other/x"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn source_file_in_package_wins_when_it_exists() {
        let dir = std::env::temp_dir().join(format!("lohuwika-emu-src-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("fpga")).unwrap();
        std::fs::write(dir.join("fpga/driver.cpp"), "").unwrap();
        assert_eq!(
            resolve_source_in(Some(&dir), "fpga/driver.cpp"),
            dir.join("fpga/driver.cpp")
        );
        assert_eq!(
            resolve_source_in(Some(&dir), "fpga/other.cpp"),
            PathBuf::from("fpga/other.cpp")
        );
        assert_eq!(
            resolve_source_in(None, "fpga/driver.cpp"),
            PathBuf::from("fpga/driver.cpp")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
