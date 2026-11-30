#!/usr/bin/env bash
# Builds an APK without Gradle: cargo for the library, the SDK build tools for the package.
# Usage: android/build.sh [x86_64|aarch64]   (emulator | phone)
set -euo pipefail
cd "$(dirname "$0")/.."
arch="${1:-x86_64}"
sdk="$HOME/Android/Sdk"
bt="$sdk/build-tools/36.0.0"
ndk="$sdk/ndk/30.0.16248370/toolchains/llvm/prebuilt/linux-x86_64/bin"
tc="$HOME/.rustup/toolchains/1.100.0-x86_64-unknown-linux-gnu/bin"
case "$arch" in x86_64) abi=x86_64 ;; aarch64) abi=arm64-v8a ;; *) echo "unknown arch"; exit 2 ;; esac
t="$arch-linux-android"
T="$(echo "$t" | tr 'a-z-' 'A-Z_')"
export "CARGO_TARGET_${T}_LINKER=$ndk/${t}26-clang"
export "CC_${t//-/_}=$ndk/${t}26-clang" "AR_${t//-/_}=$ndk/llvm-ar"
PATH="$tc:$PATH" cargo build --release --lib --target "$t"
out="target/apk-$arch"
rm -rf "$out"
mkdir -p "$out/lib/$abi"
"$ndk/llvm-strip" -o "$out/lib/$abi/libdmx9_egui.so" "target/$t/release/libdmx9_egui.so"
"$bt/aapt2" link -o "$out/raw.apk" -I "$sdk/platforms/android-37.0/android.jar" --manifest android/AndroidManifest.xml
(cd "$out" && zip -q -0 raw.apk "lib/$abi/libdmx9_egui.so")
"$bt/zipalign" -f -P 16 4 "$out/raw.apk" "$out/aligned.apk"
key="target/debug.keystore"
[ -f "$key" ] || keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias debug \
  -keyalg RSA -validity 365 -dname CN=dmx9-spike
"$bt/apksigner" sign --ks "$key" --ks-pass pass:android --out "$out/dmx9.apk" "$out/aligned.apk"
ls -l "$out/dmx9.apk" "$out/lib/$abi/libdmx9_egui.so"
