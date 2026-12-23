#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
BUILD_DIR="${BUILD_DIR:-$HOME/.cache/busya-timer-build}"
OUT_APK="${OUT_APK:-$PROJECT_DIR/BusyaTimer.apk}"
KEYSTORE="${KEYSTORE:-$BUILD_DIR/release-debug.keystore}"
ANDROID_JAR="${ANDROID_JAR:-$BUILD_DIR/android-34.jar}"
ANDROID_JAR_URL="https://raw.githubusercontent.com/Sable/android-platforms/master/android-34/android.jar"

JDK_BIN=""
if ! command -v javac >/dev/null 2>&1; then
    JAVAC_FOUND="$(find "${PREFIX:-/usr}/lib/jvm" -maxdepth 3 -name javac -type f 2>/dev/null | head -n 1 || true)"
    if [ -n "$JAVAC_FOUND" ]; then
        JDK_BIN="$(dirname "$JAVAC_FOUND")"
        PATH="$JDK_BIN:$PATH"
    fi
fi

mkdir -p "$BUILD_DIR/res_compiled" "$BUILD_DIR/gen" "$BUILD_DIR/classes" "$BUILD_DIR/dex" "$BUILD_DIR/apk_root/lib/arm64-v8a"

if [ ! -f "$ANDROID_JAR" ]; then
    echo "[0/6] Downloading android-34.jar..."
    curl -sSL "$ANDROID_JAR_URL" -o "$ANDROID_JAR"
fi

echo "[1/6] Compiling Rust cdylib (aarch64-linux-android, release)..."
SO_PATH="$BUILD_DIR/libbusya_timer.so"
rustc \
    --edition=2021 \
    --crate-type=cdylib \
    --crate-name=busya_timer \
    --target=aarch64-linux-android \
    -C opt-level=z \
    -C lto=yes \
    -C codegen-units=1 \
    -C panic=abort \
    -C strip=symbols \
    "$PROJECT_DIR/src/lib.rs" \
    -o "$SO_PATH"

cp "$SO_PATH" "$BUILD_DIR/apk_root/lib/arm64-v8a/libbusya_timer.so"

echo "[2/6] Compiling & linking Android resources with aapt2..."
rm -rf "$BUILD_DIR/res_compiled"/* "$BUILD_DIR/gen"/* "$BUILD_DIR/classes"/* "$BUILD_DIR/dex"/* \
       "$BUILD_DIR/unaligned.apk" "$BUILD_DIR/aligned.apk"

aapt2 compile --dir "$PROJECT_DIR/android/res" -o "$BUILD_DIR/res_compiled"
aapt2 link \
    -I "$ANDROID_JAR" \
    --manifest "$PROJECT_DIR/android/AndroidManifest.xml" \
    --java "$BUILD_DIR/gen" \
    -o "$BUILD_DIR/unaligned.apk" \
    "$BUILD_DIR/res_compiled"/*.flat

echo "[3/6] Compiling Java platform layer..."
javac \
    --release 8 \
    -cp "$ANDROID_JAR" \
    -d "$BUILD_DIR/classes" \
    "$BUILD_DIR/gen/org/busya/timer/R.java" \
    "$PROJECT_DIR/android/java/org/busya/timer/"*.java

echo "[4/6] Converting bytecode to DEX with d8..."
CLASS_FILES="$(find "$BUILD_DIR/classes" -name '*.class' -type f)"
d8 \
    --lib "$ANDROID_JAR" \
    --min-api 24 \
    --output "$BUILD_DIR/dex" \
    $CLASS_FILES

cp "$BUILD_DIR/dex/classes.dex" "$BUILD_DIR/apk_root/classes.dex"

echo "[5/6] Packaging classes.dex and libbusya_timer.so into APK..."
(
    cd "$BUILD_DIR/apk_root"
    zip -r -u "$BUILD_DIR/unaligned.apk" classes.dex lib/arm64-v8a/libbusya_timer.so
)

echo "[6/6] Aligning & signing APK..."
zipalign -f -p 4 "$BUILD_DIR/unaligned.apk" "$BUILD_DIR/aligned.apk"

if [ ! -f "$KEYSTORE" ]; then
    keytool -genkeypair \
        -v \
        -keystore "$KEYSTORE" \
        -storepass android \
        -alias busyatimer \
        -keypass android \
        -keyalg RSA \
        -keysize 2048 \
        -validity 10000 \
        -dname "CN=BusyaTM Timer,O=BusyaTM,C=RU"
fi

apksigner sign \
    --ks "$KEYSTORE" \
    --ks-pass pass:android \
    --key-pass pass:android \
    --ks-key-alias busyatimer \
    --out "$OUT_APK" \
    "$BUILD_DIR/aligned.apk"

apksigner verify "$OUT_APK"
ls -lh "$OUT_APK"
echo "Done! APK built at: $OUT_APK"
