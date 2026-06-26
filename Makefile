.PHONY: ci ci-full fmt clippy test doctest check-ffi wasm bindings clean

# Fast local gate — mirrors the `lint` + `test-native` jobs in
# .github/workflows/ci.yml. Pure Rust, no extra toolchains required.
ci: fmt clippy test doctest check-ffi

# Full local run — also builds the WASM target.
ci-full: ci wasm

# ── Rust gate ────────────────────────────────────────────────────────────────
fmt:
	cargo fmt --all --check

clippy:
	cargo clippy --workspace --all-targets --all-features -- -D warnings

test:
	cargo test --workspace

doctest:
	cargo test --workspace --doc

# FFI boundary guard: fails to compile if a `dyn Scheme` leaks into an exported
# UniFFI signature.
check-ffi:
	cargo check -p emvco-ffi

# ── WASM ─────────────────────────────────────────────────────────────────────
wasm:
	cargo build -p emvco-wasm --target wasm32-unknown-unknown

# ── Bindings generation (Swift + Kotlin + Python via UniFFI) ─────────────────
bindings:
	./scripts/generate-bindings.sh

# ── Housekeeping ─────────────────────────────────────────────────────────────
clean:
	cargo clean
	rm -rf pkg bindings web/pkg web/pkg-node web/node_modules
