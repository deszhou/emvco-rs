#!/usr/bin/env bash
# build-swift.sh — Build emvco-ffi for iOS/macOS targets,
# run uniffi-bindgen for Swift, then package into an XCFramework.
#
# Prerequisites:
#   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios aarch64-apple-darwin x86_64-apple-darwin
#   Xcode command line tools

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

LIB_NAME="libemvcoffi.a"
XCFRAMEWORK="swift/emvcoffiFFI.xcframework"

echo "==> Compiling emvco-ffi for iOS + macOS targets..."
for T in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios \
         aarch64-apple-darwin x86_64-apple-darwin; do
    echo "    $T"
    cargo build --release --package emvco-ffi --target "$T"
done

echo "==> Generating Swift bindings → swift/Sources/Emvco/"
cargo build --release --package emvco-ffi --bin uniffi-bindgen
./target/release/uniffi-bindgen generate \
    --library "target/aarch64-apple-ios/release/$LIB_NAME" \
    --language swift \
    --out-dir swift/Sources/Emvco

# Move generated header into a dedicated include dir for XCFramework
mkdir -p swift/Sources/emvcoffiFFI
mv swift/Sources/Emvco/emvcoffiFFI.h swift/Sources/emvcoffiFFI/
mv swift/Sources/Emvco/emvcoffiFFI.modulemap \
   swift/Sources/emvcoffiFFI/module.modulemap 2>/dev/null || true

echo "==> Creating fat libraries..."
# iOS device
lipo -create \
    "target/aarch64-apple-ios/release/$LIB_NAME" \
    -output "/tmp/emvcoffi-ios.a"
# iOS simulator (arm64 + x86_64)
lipo -create \
    "target/aarch64-apple-ios-sim/release/$LIB_NAME" \
    "target/x86_64-apple-ios/release/$LIB_NAME" \
    -output "/tmp/emvcoffi-ios-sim.a"
# macOS (arm64 + x86_64)
lipo -create \
    "target/aarch64-apple-darwin/release/$LIB_NAME" \
    "target/x86_64-apple-darwin/release/$LIB_NAME" \
    -output "/tmp/emvcoffi-macos.a"

echo "==> Packaging XCFramework → $XCFRAMEWORK"
rm -rf "$XCFRAMEWORK"
xcodebuild -create-xcframework \
    -library /tmp/emvcoffi-ios.a \
        -headers swift/Sources/emvcoffiFFI \
    -library /tmp/emvcoffi-ios-sim.a \
        -headers swift/Sources/emvcoffiFFI \
    -library /tmp/emvcoffi-macos.a \
        -headers swift/Sources/emvcoffiFFI \
    -output "$XCFRAMEWORK"

echo ""
echo "XCFramework: $XCFRAMEWORK"
echo "Swift source: swift/Sources/Emvco/"
