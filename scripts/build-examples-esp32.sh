#!/bin/sh
# SPDX-License-Identifier: GPL-2.0-or-later
# Copyright 2026 The LoHuWiKa Authors
#
# Usage: sh scripts/build-examples-esp32.sh   (after scripts/fetch-esp32.sh)
#
# Builds the ESP-IDF projects of examples/esp32s3/ (blink, ledc, uart_echo,
# idle, panic, gpio_bank1, uart_route, mem; demo, emu#020), examples/esp32/
# (blink, ledc, uart_echo, idle; emu#021; mem, emu#022; missing_pins,
# emu#044; validate, validate/bootlog for both and validate/octal for
# esp32s3, emu#045) and
# examples/esp32s3-wifi-http/ for both chips as wifi_http (emu#025),
# memory for both and memory/octal for esp32s3 (emu#080)
# with the fetched ESP-IDF v6.1.1 and xtensa-esp-elf into
#   downloads/examples/esp32s3/<name>.bin   (4 MB flash image for QEMU)
#   downloads/examples/esp32/<name>.bin
# and the ELF of the product example (emu#020: CI artifact, emu#018 package)
#   downloads/examples/esp32s3/esp32s3-demo.elf
# The Python packages of ESP-IDF come from PyPI in the exact versions of
# examples/esp32s3/python-requirements.txt (venv downloads/esp32/python).
# Needs: python3 with venv, cmake, ninja.

set -u

fail() {
    printf 'error %s\n' "$*" >&2
    exit 1
}
# End of a build log, then the error: CI does not keep the log file (emu#082).
fail_log() {
    tail -n 40 "$1" >&2
    shift
    fail "$@"
}

[ -d examples/esp32s3 ] || fail "FETCH003: run from the repository root"

root=$(pwd)
d=$root/downloads/esp32
idf=$d/esp-idf-v6.1.1
tc=$d/xtensa-esp-elf/bin
[ -d "$idf" ] || fail "EMU008: target 'esp32s3' needs 'downloads/esp32/esp-idf-v6.1.1'; run scripts/fetch-esp32.sh"
[ -x "$tc/xtensa-esp32s3-elf-gcc" ] \
    || fail "EMU008: target 'esp32s3' needs 'downloads/esp32/xtensa-esp-elf'; run scripts/fetch-esp32.sh"
[ -x "$tc/xtensa-esp32-elf-gcc" ] \
    || fail "EMU008: target 'esp32' needs 'downloads/esp32/xtensa-esp-elf'; run scripts/fetch-esp32.sh"

# Python environment, made again when the pinned list changes.
req=$root/examples/esp32s3/python-requirements.txt
py=$d/python
if ! cmp -s "$req" "$py/requirements.txt" 2>/dev/null; then
    rm -rf "$py"
    python3 -m venv "$py" || fail "BUILD002: cannot make a Python venv (python3-venv installed?)"
    "$py/bin/pip" install --quiet --disable-pip-version-check -r "$req" \
        >"$d/python-install.log" 2>&1 \
        || fail "BUILD002: Python packages for ESP-IDF not installed, see downloads/esp32/python-install.log"
    cp "$req" "$py/requirements.txt"
fi

export IDF_PATH="$idf" IDF_TOOLS_PATH="$d" IDF_PYTHON_ENV_PATH="$py" IDF_COMPONENT_MANAGER=0
PATH=$tc:$py/bin:$PATH
export PATH

# build <chip> <names>: examples/<chip>/<name> into downloads/examples/<chip>/.
# A <name> of the form <dir>=<name> builds the project examples/<dir> with
# its own sdkconfig.defaults after the chip's (emu#025: esp32s3-wifi-http).
build() {
    chip=$1
    shift
    out=$root/downloads/examples/$chip
    mkdir -p "$out"
    for name in "$@"; do
        src=examples/$chip/$name
        case $name in
        *=*)
            src=examples/${name%%=*}
            name=${name#*=}
            ;;
        esac
        build=$out/build-$name
        # Settings of the project itself (mem: PSRAM, wifi_http) after the shared ones.
        defaults=$root/examples/$chip/sdkconfig.defaults
        [ -f "$src/sdkconfig.defaults" ] \
            && defaults="$defaults;$root/$src/sdkconfig.defaults"
        # Python dependencies: pinned above (idf.py sets the same flag after its check).
        cmake -G Ninja -S "$src" -B "$build" -DIDF_TARGET="$chip" \
            -DSDKCONFIG="$build/sdkconfig" \
            -DSDKCONFIG_DEFAULTS="$defaults" \
            -DPYTHON="$py/bin/python" -DPYTHON_DEPS_CHECKED=1 >"$build.log" 2>&1 \
            && ninja -C "$build" >>"$build.log" 2>&1 \
            || fail_log "$build.log" \
                "BUILD001: $name does not build, see downloads/examples/$chip/build-$name.log"
        (cd "$build" && "$py/bin/python" -m esptool --chip "$chip" merge-bin --pad-to-size 4MB \
            -o "$out/$name.bin" @flash_args) >>"$build.log" 2>&1 \
            || fail "BUILD001: $name: no flash image, see downloads/examples/$chip/build-$name.log"
    done
    printf 'build-examples-esp32: downloads/examples/%s/{%s}.bin\n' "$chip" \
        "$(echo "$@" | sed 's/[^ ]*=//g' | tr ' ' ',')"
}
# validate/octal (octal PSRAM), validate/bootlog (ESP-IDF boot log on): images
# downloads/examples/<chip>/validate/<name>.bin.
mkdir -p downloads/examples/esp32s3/validate downloads/examples/esp32/validate
build esp32s3 blink ledc uart_echo demo idle panic gpio_bank1 uart_route mem power validate validate/octal \
    validate/bootlog esp32s3-wifi-http=wifi_http
cp downloads/examples/esp32s3/build-demo/esp32s3-demo.elf downloads/examples/esp32s3/esp32s3-demo.elf \
    || fail "BUILD001: demo: no ELF, see downloads/examples/esp32s3/build-demo.log"
build esp32 blink ledc uart_echo idle mem missing_pins validate validate/bootlog esp32s3-wifi-http=wifi_http
# gpio_in (emu#046): GPIO inputs and interrupts, both chips.
build esp32s3 gpio_in
# sleep (emu#063): light and deep sleep.
build esp32s3 sleep
# wifi_sleep (emu#073): Wi-Fi in light and deep sleep.
build esp32s3 esp32s3-wifi-sleep=wifi_sleep
build esp32 gpio_in
# adc (emu#047): one-shot ADC, one source for both chips.
build esp32s3 esp32-adc=adc
build esp32 esp32-adc=adc
# adc_dma, adc_wifi (emu#075): DMA conversions; ADC2 while Wi-Fi runs.
build esp32s3 esp32-adc-dma=adc_dma
build esp32 esp32-adc-dma=adc_dma esp32-adc-wifi=adc_wifi
# ble_sensor (emu#027): Bluetooth LE with NimBLE, both chips.
build esp32s3 esp32s3-ble-sensor=ble_sensor
build esp32 esp32s3-ble-sensor=ble_sensor
# espnow_sender, espnow_receiver, espnow_keys (emu#026): ESP-NOW, both chips.
build esp32s3 espnow-pair/sender=espnow_sender espnow-pair/receiver=espnow_receiver \
    espnow-pair/keys=espnow_keys
build esp32 espnow-pair/sender=espnow_sender espnow-pair/receiver=espnow_receiver
# matrix (emu#079): command firmware of the chip matrix run, both chips.
build esp32s3 matrix
build esp32 matrix
# i2c_wire (emu#097): edge cases of the I2C master model, ESP32.
build esp32 i2c_wire
# memory (emu#080): memory limits and NVS retention per matrix, both chips;
# memory/octal for octal PSRAM: downloads/examples/esp32s3/memory/octal.bin.
mkdir -p downloads/examples/esp32s3/memory
build esp32s3 memory memory/octal
build esp32 memory
# spi_bytes (emu#098): 8 and 16 bit access to the SPI2 registers, both chips.
build esp32s3 esp32-spi-bytes=spi_bytes
build esp32 esp32-spi-bytes=spi_bytes
