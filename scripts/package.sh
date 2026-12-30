#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
#
# Release package for Linux x86_64 (emu#018 R1, R3, R5, R6):
#   scripts/package.sh
# needs the filled downloads/ folder (fetch and build scripts, see README) and
# writes to dist/:
#   lohuwika-emu-<version>-x86_64-unknown-linux-gnu.zip
#     lohuwika-emu, emulators/ (layout: docs/PACKAGE.md), examples/, licenses/,
#     manifest.json (version, SHA-256 and size per file, R6)
#   lohuwika-emu-<version>-source.zip
#     the repository at HEAD (with qemu/ patches and simavr/bridge.c) and the
#     upstream sources of the shipped GPL and LGPL programs (R3)
#   SHA256SUMS (one line per archive)
# Never shipped: the ESP32-S3 ROM (R10) and the ESP32 ROMs (emu#043), all
# taken from a variable, the cache or a download at the first start,
# lohuwika-rtl and downloads/rtl-cache (R5), Verilator *_dbg programs,
# compilers and ESP-IDF.
# Same commit and inputs give the same bytes (sorted entries, commit time).
# Build host: Ubuntu 22.04 (R8: the oldest supported glibc) with patchelf,
# dpkg and deb-src entries (library sources).
# LOHUWIKA_EMU_PACKAGE_BINARY=<path>: use this lohuwika-emu instead of building it
# (tests).
set -euo pipefail

fail() { echo "package: $*" >&2; exit 1; }

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
# Linux x86_64 here; Windows: scripts/package.ps1; macOS: later ticket.
[ "$(uname -s)" = "Linux" ] || fail "only Linux x86_64 is supported"
[ "$(uname -m)" = "x86_64" ] || fail "only x86_64 is supported"
[ -z "$(git status --porcelain)" ] || fail "working tree not clean"

version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -n 1)"
[ -n "$version" ] || fail "no version in Cargo.toml"
for tag in $(git tag --points-at HEAD); do
  case "$tag" in
    v[0-9]*) [ "$tag" = "v$version" ] || fail "tag $tag does not match Cargo.toml $version" ;;
  esac
done
epoch="$(git log -1 --format=%ct)"

d=downloads
# need <file> <script>: input of the package, made by <script>.
need() { [ -e "$d/$1" ] || fail "missing $d/$1; run scripts/$2"; }
need simavr/lohuwika-emu-simavr fetch-avr.sh
need avr/simavr-1.7.tar.gz fetch-avr.sh
need avr/simavr-1.7/COPYING fetch-avr.sh
need esp32/qemu/bin/qemu-system-xtensa build-qemu.sh
need esp32/qemu/share/qemu build-qemu.sh
need esp32/qemu-src.tar.xz build-qemu.sh
need esp32/qemu-src/COPYING build-qemu.sh
need esp32/qemu-src/COPYING.LIB build-qemu.sh
need renode/renode fetch-stm32.sh
need renode/Renode.deps.json fetch-stm32.sh
need verilator/install/bin/verilator fetch-verilator.sh
need verilator/install/.lohuwika-sha256 fetch-verilator.sh
need verilator/verilator-5.054.tar.gz fetch-verilator.sh
need verilator/verilator-5.054/LICENSE fetch-verilator.sh
need examples/avr/blink.elf build-examples-avr.sh
need examples/esp32s3/blink.bin build-examples-esp32.sh
need examples/esp32/blink.bin build-examples-esp32.sh
need examples/stm32/f4/blink.elf build-examples-stm32.sh
need examples/stm32/g0/blink.elf build-examples-stm32.sh
# Platform files of the repository: renode/ next to the program (emu#081).
for f in lohuwika.resc stm32f4.repl stm32g0.repl; do
  [ -f "renode/$f" ] || fail "missing renode/$f in the repository"
done

binary="${LOHUWIKA_EMU_PACKAGE_BINARY:-}"
if [ -z "$binary" ]; then
  # Paths remapped: no local paths of the build machine in the binary.
  cargo_home="${CARGO_HOME:-$HOME/.cargo}"
  RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$cargo_home=cargo --remap-path-prefix=$root=lohuwika-emu" \
    cargo build --release --locked -p lohuwika-emu
  binary="target/release/lohuwika-emu"
fi
[ -f "$binary" ] || fail "binary $binary not found"

platform="x86_64-unknown-linux-gnu"
name="lohuwika-emu-$version-$platform"
source_name="lohuwika-emu-$version-source"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# ------------------------------------------------------------------ package
stage="$work/$name"
e="$stage/emulators"
mkdir -p "$e/simavr" "$e/esp32/qemu/bin" "$e/esp32/qemu/share" "$e/verilator" \
  "$stage/examples" "$stage/licenses"
cp "$binary" "$stage/lohuwika-emu"
for f in LICENSE THIRD_PARTY.md README.md CHANGELOG.md; do
  cp "$f" "$stage/"
done
cp -L "$d/simavr/lohuwika-emu-simavr" "$e/simavr/"
cp -L "$d/esp32/qemu/bin/qemu-system-xtensa" "$e/esp32/qemu/bin/"
# QEMU data without the Espressif ROM images (R10: terms not settled).
cp -rL "$d/esp32/qemu/share/qemu" "$e/esp32/qemu/share/"
find "$e/esp32/qemu/share/qemu" -name 'esp32*_rom*.bin' -delete
cp -rL "$d/renode" "$e/renode"
rm -f "$e/renode/.lohuwika-sha256"
# Verilator without the debug programs (R1).
cp -rL "$d/verilator/install" "$e/verilator/install"
find "$e/verilator/install" -name '*_dbg' -delete
# RTL driver source: compiled into lohuwika-rtl at start (R7: from the package).
mkdir -p "$e/fpga"
cp fpga/driver.cpp "$e/fpga/driver.cpp"
# Own Renode platform files and models, found as renode/ next to the program
# (emu#081): without them stm32f4 and stm32g0 stop with EMU091.
mkdir -p "$stage/renode"
git ls-files -z renode | xargs -0 -I{} cp {} "$stage/renode/"
# Built example firmware only (no build folders or logs).
for sub in avr esp32 esp32s3 stm32/f4 stm32/g0; do
  [ -d "$d/examples/$sub" ] || continue
  mkdir -p "$stage/examples/$sub"
  find "$d/examples/$sub" -maxdepth 1 -type f \( -name '*.elf' -o -name '*.hex' -o -name '*.bin' \) \
    -exec cp {} "$stage/examples/$sub/" \;
done

l="$stage/licenses"
cp LICENSE "$l/lohuwika-emu-GPL-2.0-or-later.txt"
cp "$d/esp32/qemu-src/COPYING" "$l/QEMU-COPYING.txt"
cp "$d/esp32/qemu-src/COPYING.LIB" "$l/QEMU-COPYING.LIB.txt"
cp "$d/avr/simavr-1.7/COPYING" "$l/simavr-COPYING.txt"
cp "$d/verilator/verilator-5.054/LICENSE" "$l/Verilator-LICENSE.txt"
cat >"$l/README.md" <<EOF
# Licences of lohuwika-emu $version ($platform)

| Part | Licence | Text |
|---|---|---|
| \`lohuwika-emu\` | GPL-2.0-or-later | \`lohuwika-emu-GPL-2.0-or-later.txt\` |
| \`emulators/esp32/qemu/\` (QEMU, Espressif fork, with the patches in \`qemu/\` of the source) | GPL-2.0, some files GPL-2.0-only; parts LGPL-2.1 | \`QEMU-COPYING.txt\`, \`QEMU-COPYING.LIB.txt\` |
| \`emulators/simavr/lohuwika-emu-simavr\` (simavr 1.7 and \`simavr/bridge.c\`) | shipped under GPL-3.0 terms | \`simavr-COPYING.txt\` |
| \`emulators/renode/\` (Renode portable with its .NET runtime) | MIT; bundled parts: own licences | \`emulators/renode/licenses/\` |
| \`renode/\` (own Renode platform files and models, compiled by Renode at start) | GPL-2.0-or-later | \`lohuwika-emu-GPL-2.0-or-later.txt\` |
| \`emulators/fpga/driver.cpp\` (RTL driver source) | GPL-2.0-or-later | \`lohuwika-emu-GPL-2.0-or-later.txt\` |
| \`emulators/verilator/\` (Verilator) | LGPL-3.0-only OR Artistic-2.0 | \`Verilator-LICENSE.txt\` |
| \`emulators/lib/\` (bundled libraries, R8) | per library | \`libs/libraries.md\`, \`libs/<package>.copyright\` |
| \`examples/\` (built example firmware) | see \`THIRD_PARTY.md\` (libraries of the toolchains and ESP-IDF) | \`THIRD_PARTY.md\` |

Source: \`SOURCE.md\`. Versions and SHA-256: \`THIRD_PARTY.md\`.
EOF
cat >"$l/SOURCE.md" <<EOF
# Source code

The complete corresponding source of this package is the archive
\`$source_name.zip\`, published next to this package
(<https://github.com/H-Held/lohuwika-emu/releases/tag/v$version>). It holds
the lohuwika-emu repository at the commit of this package (with the QEMU
patches in \`qemu/\` and \`simavr/bridge.c\`) and the unchanged upstream
source archives of QEMU, simavr and Verilator; the scripts in \`scripts/\`
rebuild every shipped program from them.

Written offer: for three years after this release, anyone can get the same
source on a physical medium for no more than the cost of copying, by opening
an issue at <https://github.com/H-Held/lohuwika-emu/issues>.
EOF

# R8: libraries beyond glibc, libstdc++ and libgcc go to emulators/lib/ with
# $ORIGIN run paths; every ELF program outside Renode (it brings its own).
programs=("$stage/lohuwika-emu")
while IFS= read -r -d '' file; do
  if [ "$(head -c 4 "$file" | od -An -tx1 | tr -d ' \n')" = "7f454c46" ]; then
    programs+=("$file")
  fi
done < <(find "$e" -path "$e/renode" -prune -o -type f -perm -u+x -print0 | LC_ALL=C sort -z)
scripts/bundle-libs.sh "$e/lib" "$l/libs" "${programs[@]}"
mv "$l/libs/sources.txt" "$work/lib-sources.txt"

find "$stage" -type d -exec chmod 755 {} +
find "$stage" -type f -exec chmod u+rw,go+r {} +
# R5: no RTL model program in the package.
if find "$stage" -name 'lohuwika-rtl*' | grep -q .; then fail "lohuwika-rtl must not be shipped"; fi

python3 -I scripts/package_zip.py "$stage" "$work/$name.zip" "$epoch" \
  manifest lohuwika-emu "$version" "$platform"

# ------------------------------------------------------------------- source
src="$work/$source_name"
mkdir -p "$src/upstream"
git archive --format=tar --prefix=lohuwika-emu/ HEAD | tar -xf - -C "$src"
cp "$d/esp32/qemu-src.tar.xz" "$src/upstream/qemu-esp_develop_9.2.2_20261109-src.tar.xz"
cp "$d/avr/simavr-1.7.tar.gz" "$src/upstream/simavr-1.7.tar.gz"
cp "$d/verilator/verilator-5.054.tar.gz" "$src/upstream/verilator-5.054.tar.gz"
# Sources of the bundled libraries (R3, R8): Debian source packages.
if [ -s "$work/lib-sources.txt" ]; then
  mkdir -p "$src/upstream/libs"
  (cd "$src/upstream/libs" && xargs apt-get source --download-only -qq <"$work/lib-sources.txt" >/dev/null) ||
    fail "cannot download the library sources (apt-get source; deb-src entries enabled?)"
fi
# Sources of the DLLs of the Windows QEMU (scripts/build-qemu-windows.sh;
# the Windows package, scripts/package.ps1, points to this archive).
if [ -d "$d/esp32/qemu-win-sources" ]; then
  mkdir -p "$src/upstream/windows"
  cp -L "$d/esp32/qemu-win-sources/"* "$src/upstream/windows/"
fi
cat >"$src/README.md" <<EOF
# Source of lohuwika-emu $version

- \`lohuwika-emu/\`: the repository at commit $(git rev-parse HEAD).
- \`upstream/\`: unchanged source archives (SHA-256 in \`lohuwika-emu/THIRD_PARTY.md\`);
  \`upstream/libs/\`: Debian source packages of the libraries in
  \`emulators/lib/\` of the package (list: \`licenses/libs/libraries.md\` there).
- \`upstream/windows/\` (when built): libslirp and the Fedora MinGW source
  packages of the DLLs next to \`qemu-system-xtensa.exe\` in the Windows
  package (list: \`licenses/qemu-dlls/libraries.md\` there).

Build: put the archives into \`lohuwika-emu/downloads/\` as the scripts expect
(\`esp32/qemu-src.tar.xz\`, \`avr/simavr-1.7.tar.gz\`,
\`verilator/verilator-5.054.tar.gz\`) and run \`scripts/build-qemu.sh\`,
\`scripts/fetch-avr.sh\`, \`scripts/fetch-verilator.sh\` (they keep a file
whose SHA-256 matches), then \`cargo build --release\`.
EOF
find "$src" -type d -exec chmod 755 {} +
find "$src" -type f -exec chmod u+rw,go+r {} +
if find "$src" -name 'lohuwika-rtl*' | grep -q .; then fail "lohuwika-rtl must not be in the source"; fi
python3 -I scripts/package_zip.py "$src" "$work/$source_name.zip" "$epoch"

# ------------------------------------------------------------------- output
mkdir -p dist
mv "$work/$name.zip" "$work/$source_name.zip" dist/
sums="dist/SHA256SUMS"
touch "$sums"
{
  grep -v -e "  $name.zip\$" -e "  $source_name.zip\$" "$sums" || true
  (cd dist && sha256sum "$name.zip" "$source_name.zip")
} | LC_ALL=C sort -k2 >"$work/SHA256SUMS"
mv "$work/SHA256SUMS" "$sums"
echo "dist/$name.zip"
echo "dist/$source_name.zip"
