//! # emvco-core
//!
//! EMVCo Merchant-Presented QR codec — pure Rust, zero runtime dependencies.
//!
//! ## Layers
//!
//! | Module | Responsibility |
//! |--------|---------------|
//! | [`tlv`] | ASCII TLV encode / decode |
//! | [`crc`] | CRC-16/CCITT-FALSE (poly 0x1021, init 0xFFFF) |
//! | [`amount`] | Fixed-point [`Amount`] — no `f64` for money |
//! | [`qr`] | [`EmvcoQr`] — parsed QR payload with tag accessors |
//! | [`error`] | [`EmvcoError`] — unified error type |
//! | [`constants`] | Tag IDs, GUIDs, currency & country codes |
//! | [`scheme`] | [`Scheme`] trait, registry, and FFI-safe `detect_scheme_id` |
//! | [`schemes`] | Country-specific scheme implementations |
//!
//! ## Feature flags
//!
//! | Flag | Schemes included |
//! |------|-----------------|
//! | `vn` (default) | VietQR (NAPAS) |
//! | `ph` | QR Ph — reserved, not yet implemented |
//! | `th` | PromptPay / TrueMoney — reserved |
//! | `kh` | BCEL OneProof — reserved |
//! | `la` | Laos — reserved |
//! | `full` | All of the above |
//!
//! This crate has **no runtime dependencies**. All FFI (`uniffi` / `wasm-bindgen`)
//! declarations live in the binding crates, which convert to/from these types.

pub mod amount;
pub mod constants;
pub mod crc;
pub mod error;
pub mod qr;
pub mod scheme;
pub mod schemes;
pub mod tlv;

// Re-export the most commonly used types at crate root for convenience.
pub use amount::{Amount, Currency};
pub use error::EmvcoError;
pub use qr::EmvcoQr;
pub use scheme::{detect_all_scheme_ids, detect_scheme_id, Scheme, SchemeFamily};
