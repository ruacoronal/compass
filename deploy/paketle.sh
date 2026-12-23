#!/usr/bin/env bash
# Tum paketleri uretir: dist/ ve dist/yayin/.  Windows + Git Bash; NSIS, NDK ve JDK $COMPASS_TOOLS altinda.
set -euo pipefail
cd "$(dirname "$0")/.."; . ./env.sh
V="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"; W="$(pwd -W 2>/dev/null || pwd)"; H="$(cygpath -w "$HOME" 2>/dev/null || echo "$HOME")"
B="${CARGO_TARGET_DIR:-$W/target}"
# Derleyen kisinin klasor yollari ikililere girmesin.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$H=~"$'\x1f'"--remap-path-prefix=$(cygpath -w "$W" 2>/dev/null || echo "$W")=."
D="$B/hazir" # calisan bir kopya kilitlemesin diye dist disinda hazirlanir
rm -rf dist/yayin "$D"; mkdir -p dist/yayin "$D"/{windows,linux-x64,linux-arm64}
CARGO_TARGET_DIR=$B/win cargo build -q --release & a=$!
( for t in x86_64 aarch64; do CARGO_TARGET_DIR=$B/linux cargo build -q --release --no-default-features --target $t-unknown-linux-musl --bins; done ) & b=$!
wait $a; wait $b
CARGO_TARGET_DIR=$B/apk bash android/hepsi.sh "$W/dist/yayin/Compass-$V.apk"
cp "$B"/win/release/{compass,compass-server}.exe assets/WebView2Loader.dll "$D/windows/"
for t in x64:x86_64 arm64:aarch64; do
  d="$D/linux-${t%:*}"; cp "$B/linux/${t#*:}-unknown-linux-musl/release/"{compass,compass-server} deploy/{Dockerfile,docker-compose.yml,kur-linux.sh} "$d/"
  tar --owner=0 --group=0 --mode=755 -czf "dist/yayin/Compass-$V-linux-${t%:*}.tar.gz" -C "$D" "linux-${t%:*}"
done
cd deploy
"$TOOLS/nsis/mingw64/bin/makensis" -V2 -INPUTCHARSET UTF8 -DSURUM=$V -DKAYNAK="$D/windows" -DCIKTI=../dist/yayin/Compass-Kurulum-$V.exe ${NSIS_EK:-} compass.nsi
cd ../dist/yayin; sha256sum * > SHA256SUMS.txt; cat SHA256SUMS.txt
