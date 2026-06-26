//! PromptPay BillPayment — biller QR (Tag 30).
//!
//! AID: `A000000677010112`
//!
//! **Template shell:** the scheme detector (`matches`) and the public type
//! surface are present, but [`generate`] / [`validate`] are unimplemented
//! (`todo!()`). Fill in the bodies when implementing this scheme.

use crate::{
    constants::*,
    error::EmvcoError,
    scheme::{Scheme, SchemeFamily, SchemeInput},
};

// ── Scheme detector ───────────────────────────────────────────────────────────

/// Matches when tag 30, sub-tag 00 equals the PromptPay Bill Payment AID.
pub struct PromptPayBill;

impl Scheme for PromptPayBill {
    fn id(&self) -> &'static str {
        "th.promptpay.bill"
    }
    fn country(&self) -> &'static str {
        COUNTRY_TH
    }
    fn provider(&self) -> &'static str {
        "PromptPay"
    }
    fn family(&self) -> SchemeFamily {
        SchemeFamily::Emvco
    }
    fn matches(&self, input: &SchemeInput) -> bool {
        input
            .qr
            .and_then(|q| q.get_sub_value(TAG_MAI_PROMPTPAY_BILL, "00"))
            == Some(GUID_PROMPTPAY_BILL)
    }
}

// ── Config / Result ───────────────────────────────────────────────────────────

/// Input for [`generate`].
pub struct PromptPayBillConfig {
    /// Biller ID: National ID or Tax ID + 2-char suffix (e.g. `"123456789012300"`).
    pub biller_id: String,
    /// Reference 1 — mandatory.
    pub ref1: String,
    /// Reference 2 — optional.
    pub ref2: Option<String>,
    /// Reference 3 — written into tag 62, sub-tag 07.
    pub ref3: Option<String>,
    pub amount: Option<crate::amount::Amount>,
}

/// Output of [`validate`].
pub struct PromptPayBillResult {
    pub biller_id: String,
    pub ref1: String,
    pub ref2: Option<String>,
    pub ref3: Option<String>,
    /// Raw tag-54 string, verbatim.
    pub amount: Option<String>,
}

// ── Generate ──────────────────────────────────────────────────────────────────

/// Generate a PromptPay BillPayment QR payload.
pub fn generate(config: &PromptPayBillConfig) -> Result<String, EmvcoError> {
    let _ = config;
    todo!("PromptPay BillPayment generate: not implemented in this template")
}

// ── Validate ──────────────────────────────────────────────────────────────────

/// Parse and validate a PromptPay BillPayment payload.
pub fn validate(payload: &str) -> Result<PromptPayBillResult, EmvcoError> {
    let _ = payload;
    todo!("PromptPay BillPayment validate: not implemented in this template")
}
