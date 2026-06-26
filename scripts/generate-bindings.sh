#!/usr/bin/env bash
# generate-bindings.sh — Build emvco-ffi and generate Swift/Kotlin bindings.
#
# Usage:
#   ./scripts/generate-bindings.sh [--target <triple>]
#
# Output:
#   android/lib/src/main/kotlin/io/emvco/   — Kotlin source
#   swift/Sources/Emvco/                     — Swift source

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

TARGET="${1:-}"
if [[ "$TARGET" == "--target" ]]; then TARGET="$2"; shift 2; fi

# Resolve the real target directory (respects CARGO_TARGET_DIR / .cargo config).
TARGET_DIR="$(cargo metadata --format-version 1 | python3 -c 'import sys,json;print(json.load(sys.stdin)["target_directory"])')"

echo "==> Building emvco-ffi (release)..."
if [[ -n "$TARGET" ]]; then
    cargo build --release --package emvco-ffi --target "$TARGET"
    LIB_DIR="$TARGET_DIR/$TARGET/release"
else
    cargo build --release --package emvco-ffi
    LIB_DIR="$TARGET_DIR/release"
fi

case "$(uname)" in
    Darwin) LIB="$LIB_DIR/libemvcoffi.dylib" ;;
    Linux)  LIB="$LIB_DIR/libemvcoffi.so" ;;
    *)      LIB="$LIB_DIR/emvcoffi.dll" ;;
esac

[[ -f "$LIB" ]] || { echo "ERROR: library not found at $LIB" >&2; exit 1; }
echo "    library: $LIB"

echo "==> Building uniffi-bindgen..."
cargo build --release --package emvco-ffi --bin uniffi-bindgen
BINDGEN="$TARGET_DIR/release/uniffi-bindgen"

echo "==> Generating Kotlin bindings → android/lib/src/main/kotlin/"
"$BINDGEN" generate --library "$LIB" --language kotlin \
    --out-dir android/lib/src/main/kotlin

echo "==> Generating Swift bindings → swift/Sources/Emvco/"
"$BINDGEN" generate --library "$LIB" --language swift \
    --out-dir swift/Sources/Emvco

echo ""
echo "Done."
