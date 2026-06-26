//! EMVCo QR — UniFFI bindings for Swift and Kotlin.
//!
//! All business logic lives in [`emvco_core`]. This crate is a thin wrapper:
//! - Re-declares types with `#[derive(uniffi::...)]` so they cross the FFI boundary.
//! - Exports free functions via `#[uniffi::export]`.
//! - Guarantees that `dyn Scheme` never appears in any exported signature.
//!
//! # Structure
//!
//! | Module | Contents |
//! |--------|----------|
//! | `error` | `EmvcoError` FFI mirror + `From` conversion |
//! | `amount` | `Amount` + `Currency` + `From` conversions |
//! | `qr` | `EmvcoQr` Object + `parse_qr` / `parse_qr_strict` |
//! | `schemes` | `detect_scheme_id` / `detect_all_scheme_ids` |
//!
//! Per-scheme generate/validate are not exported yet — the underlying
//! `emvco_core` implementations are template shells (`todo!()`).
//!
//! # No `build.rs` / No `.udl`
//!
//! Pure proc-macro mode: `uniffi::setup_scaffolding!()` handles everything at
//! compile time — no build script needed.

uniffi::setup_scaffolding!();

mod amount;
mod error;
mod qr;
mod schemes;

pub use amount::{Amount, Currency};
pub use error::EmvcoError;
pub use qr::{parse_qr, parse_qr_strict, EmvcoQr};
pub use schemes::{detect_all_scheme_ids, detect_scheme_id};
