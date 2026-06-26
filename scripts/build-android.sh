#!/usr/bin/env bash
# build-android.sh — Cross-compile emvco-ffi for Android ABI targets,
# run uniffi-bindgen for Kotlin, then assemble the AAR via Gradle.
#
# Prerequisites:
#   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
#   cargo install cargo-ndk
#   Android SDK + NDK installed (set ANDROID_NDK_HOME)

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

TARGETS=(aarch64-linux-android armv7-linux-androideabi x86_64-linux-android)
ABI_MAP=(arm64-v8a armeabi-v7a x86_64)

echo "==> Cross-compiling emvco-ffi for Android..."
for i in "${!TARGETS[@]}"; do
    T="${TARGETS[$i]}"
    ABI="${ABI_MAP[$i]}"
    echo "    $T → android/lib/src/main/jniLibs/$ABI/"
    cargo ndk --target "$T" --platform 24 \
        build --release --package emvco-ffi
    mkdir -p "android/lib/src/main/jniLibs/$ABI"
    cp "target/$T/release/libemvcoffi.so" \
       "android/lib/src/main/jniLibs/$ABI/libemvcoffi.so"
done

echo "==> Generating Kotlin bindings..."
cargo build --release --package emvco-ffi --bin uniffi-bindgen
./target/release/uniffi-bindgen generate \
    --library target/aarch64-linux-android/release/libemvcoffi.so \
    --language kotlin \
    --out-dir android/lib/src/main/kotlin

echo "==> Assembling AAR..."
cd android
./gradlew :lib:assembleRelease
cd ..

echo ""
echo "AAR: android/lib/build/outputs/aar/lib-release.aar"
