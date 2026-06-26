//! PromptPay AnyID — person-to-person QR transfer (Tag 29).
//!
//! AID: `A000000677010111`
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

/// Matches when tag 29, sub-tag 00 equals the PromptPay P2P AID.
pub struct PromptPayAnyId;

impl Scheme for PromptPayAnyId {
    fn id(&self) -> &'static str {
        "th.promptpay.anyid"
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
            .and_then(|q| q.get_sub_value(TAG_MAI_PROMPTPAY_P2P, "00"))
            == Some(GUID_PROMPTPAY_P2P)
    }
}

// ── Proxy type ────────────────────────────────────────────────────────────────

/// Identifies the recipient kind and determines which sub-tag is used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProxyType {
    /// Mobile number (`0XXXXXXXXX`). Sub-tag `"01"`.
    Msisdn,
    /// National ID or Tax ID. Sub-tag `"02"`.
    NatId,
    /// E-Wallet ID. Sub-tag `"03"`.
    EWalletId,
    /// Bank Account (reserved). Sub-tag `"04"`.
    BankAcc,
}

impl ProxyType {
    /// The TLV sub-tag id for this proxy type.
    pub fn sub_tag_id(&self) -> &'static str {
        match self {
            Self::Msisdn => "01",
            Self::NatId => "02",
            Self::EWalletId => "03",
            Self::BankAcc => "04",
        }
    }

    /// Parse from a sub-tag id string.
    pub fn from_sub_tag_id(s: &str) -> Option<Self> {
        match s {
            "01" => Some(Self::Msisdn),
            "02" => Some(Self::NatId),
            "03" => Some(Self::EWalletId),
            "04" => Some(Self::BankAcc),
            _ => None,
        }
    }
}

// ── Config / Result ───────────────────────────────────────────────────────────

/// Input for [`generate`].
pub struct PromptPayAnyIdConfig {
    pub proxy_type: ProxyType,
    /// Recipient identifier (local format for MSISDN: `0XXXXXXXXX`).
    pub target: String,
    pub amount: Option<crate::amount::Amount>,
}

/// Output of [`validate`].
pub struct PromptPayAnyIdResult {
    pub proxy_type: ProxyType,
    /// Recipient identifier, normalised to local format (MSISDN: `0XXXXXXXXX`).
    pub target: String,
    /// Raw tag-54 value, kept verbatim.
    pub amount: Option<String>,
}

// ── Generate ──────────────────────────────────────────────────────────────────

/// Generate a PromptPay AnyID QR payload.
pub fn generate(config: &PromptPayAnyIdConfig) -> Result<String, EmvcoError> {
    let _ = config;
    todo!("PromptPay AnyID generate: not implemented in this template")
}

// ── Validate ──────────────────────────────────────────────────────────────────

/// Parse and validate a PromptPay AnyID payload.
pub fn validate(payload: &str) -> Result<PromptPayAnyIdResult, EmvcoError> {
    let _ = payload;
    todo!("PromptPay AnyID validate: not implemented in this template")
}
