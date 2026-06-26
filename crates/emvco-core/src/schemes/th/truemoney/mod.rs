pub mod generate;

pub use generate::{generate, TrueMoneyConfig};

use crate::{
    constants::*,
    scheme::{Scheme, SchemeFamily, SchemeInput},
};

/// Scheme detector for TrueMoney wallet QR.
///
/// Matches tag 29 with P2P AID and sub-tag 03 (E-Wallet ID) present.
pub struct TrueMoney;

impl Scheme for TrueMoney {
    fn id(&self) -> &'static str {
        "th.truemoney"
    }
    fn country(&self) -> &'static str {
        COUNTRY_TH
    }
    fn provider(&self) -> &'static str {
        "TrueMoney"
    }
    fn family(&self) -> SchemeFamily {
        SchemeFamily::Emvco
    }
    fn matches(&self, input: &SchemeInput) -> bool {
        let qr = match input.qr {
            Some(q) => q,
            None => return false,
        };
        qr.get_sub_value(TAG_MAI_PROMPTPAY_P2P, "00") == Some(GUID_PROMPTPAY_P2P)
            && qr.get_sub_value(TAG_MAI_PROMPTPAY_P2P, "03").is_some()
    }
}
