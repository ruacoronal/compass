#!/usr/bin/env bash
# APK uretir. Gradle ve Android Studio gerekmez; araclar $COMPASS_TOOLS altindadir.
# Kullanim: android/build.sh <arm64 compass-server> <cikti.apk> [x86_64 compass-server]
set -euo pipefail
cd "$(dirname "$0")"; . ../env.sh
BIN="$1"; OUT="$2"; AT="$TOOLS/android"; W="$(mktemp -d)"; trap 'rm -rf "$W"' EXIT
command -v cygpath >/dev/null && { W="$(cygpath -m "$W")"; AT="$(cygpath -m "$AT")"; SEP=';'; } || SEP=':'
mkdir -p "$W/cls" "$W/dex" "$W/apk/lib/arm64-v8a" "$W/sign"
javac -nowarn -source 11 -target 11 -encoding UTF-8 -cp "$AT/android.jar" -d "$W/cls" java/com/compass/files/*.java 2>&1 | grep -v "warning" || true
java -cp "$AT/r8.jar" com.android.tools.r8.D8 --release --min-api 26 --lib "$AT/android.jar" --output "$W/dex" "$W"/cls/com/compass/files/*.class
"$AT/aapt2" compile --dir res -o "$W/res.zip"
"$AT/aapt2" link -I "$AT/android.jar" --manifest AndroidManifest.xml -o "$W/base.apk" "$W/res.zip"
cp "$W/dex/classes.dex" "$W/apk/"; cp "$BIN" "$W/apk/lib/arm64-v8a/libcompass.so"
if [ -n "${3:-}" ]; then mkdir -p "$W/apk/lib/x86_64"; cp "$3" "$W/apk/lib/x86_64/libcompass.so"; fi
jar --update --file "$W/base.apk" --no-manifest -C "$W/apk" classes.dex -C "$W/apk" lib
KEY="${COMPASS_KEYSTORE:-$TOOLS/pusula.keystore}"
[ -f "$KEY" ] || keytool -genkeypair -keystore "$KEY" -storetype PKCS12 -storepass "${COMPASS_KEY_PASS:-android}" -alias pusula -keyalg RSA -keysize 3072 -validity 10000 -dname "CN=Compass" 2>/dev/null
command -v cygpath >/dev/null && KEY="$(cygpath -m "$KEY")"
javac -d "$W/sign" -cp "$AT/apksig.jar" tools/Sign.java
java -cp "$W/sign$SEP$AT/apksig.jar" Sign "$KEY" "$W/base.apk" "$OUT"
