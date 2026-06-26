//! VietQR — Vietnam inter-bank QR transfer standard (NAPAS).
//!
//! Merchant Account Info tag: **38**, sub-tag `00` GUID: `A000000727`.
//!
//! **Template shell:** the scheme detector (`matches`) and the public type
//! surface are present, but [`generate`] / [`validate`] are unimplemented
//! (`todo!()`). Fill in the bodies when implementing this scheme.

use crate::{
    constants::*,
    error::EmvcoError,
    scheme::{Scheme, SchemeFamily, SchemeInput},
};

/// NAPAS VietQR scheme identifier.
pub struct VietQr;

impl Scheme for VietQr {
    fn id(&self) -> &'static str {
        "vn.vietqr"
    }
    fn country(&self) -> &'static str {
        COUNTRY_VN
    }
    fn provider(&self) -> &'static str {
        "NAPAS"
    }
    fn family(&self) -> SchemeFamily {
        SchemeFamily::Emvco
    }
    /// Recognised when tag 38, sub-tag 00 equals the NAPAS GUID `A000000727`.
    fn matches(&self, input: &SchemeInput) -> bool {
        input.qr.and_then(|q| q.get_sub_value(TAG_MAI_VIETQR, "00")) == Some(GUID_VIETQR)
    }
}

// ── Service code ──────────────────────────────────────────────────────────────

/// VietQR transfer service codes (sub-tag 03 of tag 38).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VietQrService {
    /// Account-to-account transfer (`QRIBFTTA`).
    AccountToAccount,
    /// Account-to-card transfer (`QRIBFTTC`).
    AccountToCard,
}

impl VietQrService {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AccountToAccount => "QRIBFTTA",
            Self::AccountToCard => "QRIBFTTC",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "QRIBFTTA" => Some(Self::AccountToAccount),
            "QRIBFTTC" => Some(Self::AccountToCard),
            _ => None,
        }
    }
}

// ── Config / Result types ─────────────────────────────────────────────────────

/// Input for [`generate`].
pub struct VietQrConfig {
    /// Beneficiary bank BIN assigned by NAPAS (6 digits, sub-tag 01 of tag 38).
    pub acquirer_bin: String,
    /// Beneficiary account or card number (sub-tag 02 of tag 38).
    pub merchant_id: String,
    /// Transfer service code (sub-tag 03 of tag 38).
    pub service_code: VietQrService,
    /// Optional transaction amount. VND has exponent 0 — no fractional part.
    pub amount: Option<crate::amount::Amount>,
    /// Optional purpose / bill reference (tag 62, sub-tag 08).
    pub purpose: Option<String>,
}

/// Output of [`validate`].
///
/// `amount` is kept as a raw `Option<String>` (verbatim tag-54 value) to avoid
/// any floating-point round-trip.
pub struct VietQrResult {
    pub acquirer_bin: String,
    pub merchant_id: String,
    pub service_code: VietQrService,
    /// Raw tag-54 value, preserved exactly as received.
    pub amount: Option<String>,
    pub purpose: Option<String>,
}

// ── Generate ──────────────────────────────────────────────────────────────────

/// Generate a VietQR payload string from `config`.
pub fn generate(config: &VietQrConfig) -> Result<String, EmvcoError> {
    let _ = config;
    todo!("VietQR generate: not implemented in this template")
}

// ── Validate ──────────────────────────────────────────────────────────────────

/// Parse and validate a VietQR payload, returning structured fields.
pub fn validate(payload: &str) -> Result<VietQrResult, EmvcoError> {
    let _ = payload;
    todo!("VietQR validate: not implemented in this template")
}
