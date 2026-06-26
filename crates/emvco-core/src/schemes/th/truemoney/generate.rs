//! TrueMoney wallet QR generation.
//!
//! TrueMoney uses the same AID as PromptPay P2P (`A000000677010111`) with
//! sub-tag `03` (E-Wallet ID). The wallet ID is formatted as:
//!   `"14000" + mobile_number`  (e.g. `"0801111111"` → `"140000801111111"`)
//!
//! **Template shell:** the public type surface is present, but [`generate`] is
//! unimplemented (`todo!()`). Fill in the body when implementing this scheme.

use crate::{amount::Amount, error::EmvcoError};

/// Input for [`generate`].
pub struct TrueMoneyConfig {
    /// Recipient mobile number in local format: `0XXXXXXXXX`.
    pub mobile: String,
    pub amount: Option<Amount>,
}

/// Generate a TrueMoney wallet QR payload.
pub fn generate(config: &TrueMoneyConfig) -> Result<String, EmvcoError> {
    let _ = config;
    todo!("TrueMoney generate: not implemented in this template")
}
