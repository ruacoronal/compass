#!/usr/bin/env bash
# Cekirdegi iki mimaride derler ve APK uretir.  android/hepsi.sh <cikti.apk>
set -euo pipefail
cd "$(dirname "$0")/.."; . ./env.sh; unset RUSTFLAGS
B="${CARGO_TARGET_DIR:-$PWD/target}"; P=()
for t in aarch64 x86_64; do CARGO_TARGET_DIR="$B/android-$t" cargo build -q --release --target $t-linux-android --bin compass-server & P+=($!); done
for p in "${P[@]}"; do wait "$p"; done
android/build.sh "$B/android-aarch64/aarch64-linux-android/release/compass-server" "$1" "$B/android-x86_64/x86_64-linux-android/release/compass-server"
