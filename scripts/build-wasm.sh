#!/usr/bin/env bash
# build-wasm.sh — Build the emvco-wasm package for one or more wasm-pack targets.
#
# Usage:
#   ./scripts/build-wasm.sh [web|nodejs|bundler|no-modules|all]
#
# Defaults to "web" if no argument is given.
#
# Output:
#   pkg/web/       — ES module for browsers (import from CDN / Vite / Webpack)
#   pkg/nodejs/    — CommonJS for Node.js
#   pkg/bundler/   — ESM + .d.ts for bundlers (Webpack / Rollup) without inlined WASM
#
# Requirements:
#   - wasm-pack (cargo install wasm-pack)
#   - Rust wasm32-unknown-unknown target (rustup target add wasm32-unknown-unknown)

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"

CRATE_DIR="crates/emvco-wasm"
TARGET="${1:-web}"

build_target() {
    local t="$1"
    local out_dir="pkg/$t"
    echo "==> wasm-pack build --target $t → $out_dir"
    wasm-pack build "$CRATE_DIR" \
        --target "$t" \
        --out-dir "$REPO_ROOT/$out_dir" \
        --out-name emvco \
        --release
    echo "    done: $out_dir"
}

if [[ "$TARGET" == "all" ]]; then
    build_target web
    build_target nodejs
    build_target bundler
else
    build_target "$TARGET"
fi

echo ""
echo "WASM build complete. Files:"
find pkg -type f | sort
