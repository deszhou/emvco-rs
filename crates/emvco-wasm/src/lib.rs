//! EMVCo QR — WebAssembly (wasm-bindgen) bindings.
//!
//! All logic lives in `emvco-core`; this crate is a thin wrapper.
//!
//! # Usage (JavaScript / TypeScript)
//!
//! ```js
//! import init, {
//!   EmvcoQr,
//!   detectSchemeId, detectAllSchemeIds,
//! } from './emvco.js';
//! await init();
//! ```
//!
//! Per-scheme generate/validate are not exported yet — the underlying
//! `emvco_core` implementations are template shells (`todo!()`). Only the
//! working parse / tag-read / detect surface is bound.

use wasm_bindgen::prelude::*;

// ── Shared helper ─────────────────────────────────────────────────────────────

pub(crate) fn to_js_err(e: emvco_core::EmvcoError) -> JsError {
    JsError::new(&e.to_string())
}

// ── EmvcoQr ───────────────────────────────────────────────────────────────────

/// A parsed EMVCo Merchant-Presented QR payload.
#[wasm_bindgen]
pub struct EmvcoQr(emvco_core::EmvcoQr);

#[wasm_bindgen]
impl EmvcoQr {
    /// Parse a QR payload without CRC validation.
    pub fn parse(payload: &str) -> Result<EmvcoQr, JsError> {
        emvco_core::EmvcoQr::parse(payload)
            .map(EmvcoQr)
            .map_err(to_js_err)
    }

    /// Parse a QR payload and validate CRC-16/CCITT-FALSE.
    #[wasm_bindgen(js_name = parseStrict)]
    pub fn parse_strict(payload: &str) -> Result<EmvcoQr, JsError> {
        emvco_core::EmvcoQr::parse_strict(payload)
            .map(EmvcoQr)
            .map_err(to_js_err)
    }

    /// Return the value of top-level tag `tagId`; `undefined` if absent.
    #[wasm_bindgen(js_name = getTagValue)]
    pub fn get_tag_value(&self, tag_id: &str) -> Option<String> {
        self.0.get_tag_value(tag_id).map(str::to_string)
    }

    /// Return the value of sub-tag `subTagId` inside parent tag `tagId`.
    #[wasm_bindgen(js_name = getSubValue)]
    pub fn get_sub_value(&self, tag_id: &str, sub_tag_id: &str) -> Option<String> {
        self.0.get_sub_value(tag_id, sub_tag_id).map(str::to_string)
    }

    /// Return `true` if CRC-16/CCITT-FALSE (tag 63) is correct.
    #[wasm_bindgen(js_name = validateCrc)]
    pub fn validate_crc(&self) -> bool {
        self.0.validate_crc()
    }

    /// ISO 3166-1 alpha-2 country code from tag 58, e.g. `"VN"`.
    #[wasm_bindgen(js_name = countryCode)]
    pub fn country_code(&self) -> Option<String> {
        self.0.country_code().map(str::to_string)
    }

    /// ISO 4217 numeric currency code from tag 53, e.g. `"704"` for VND.
    #[wasm_bindgen(js_name = currencyCode)]
    pub fn currency_code(&self) -> Option<String> {
        self.0.currency_code().map(str::to_string)
    }

    /// The original raw payload string.
    #[wasm_bindgen(getter)]
    pub fn payload(&self) -> String {
        self.0.payload().to_string()
    }
}

// ── Scheme detection ──────────────────────────────────────────────────────────

/// Detect the first matching payment scheme; returns its id or `undefined`.
///
/// Example: `"vn.vietqr"`, `"th.promptpay.anyid"`, `"th.truemoney"`.
#[wasm_bindgen(js_name = detectSchemeId)]
pub fn detect_scheme_id(payload: &str) -> Option<String> {
    emvco_core::detect_scheme_id(payload)
}

/// Detect all matching schemes; returns an array of id strings.
#[wasm_bindgen(js_name = detectAllSchemeIds)]
pub fn detect_all_scheme_ids(payload: &str) -> Vec<String> {
    emvco_core::detect_all_scheme_ids(payload)
}
