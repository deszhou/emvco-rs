//! EmvcoQr — parsed QR object exposed as a UniFFI Object.

use std::sync::Arc;

use crate::error::EmvcoError;

/// A parsed EMVCo Merchant-Presented QR payload.
///
/// Constructed via [`parse_qr`] or [`parse_qr_strict`].
#[derive(uniffi::Object)]
pub struct EmvcoQr {
    pub(crate) inner: emvco_core::EmvcoQr,
}

#[uniffi::export]
impl EmvcoQr {
    /// Return the value of top-level tag `tag_id`; `None` if absent.
    pub fn get_tag_value(&self, tag_id: String) -> Option<String> {
        self.inner.get_tag_value(&tag_id).map(str::to_string)
    }

    /// Return the value of sub-tag `sub_tag_id` inside parent tag `tag_id`.
    pub fn get_sub_value(&self, tag_id: String, sub_tag_id: String) -> Option<String> {
        self.inner
            .get_sub_value(&tag_id, &sub_tag_id)
            .map(str::to_string)
    }

    /// Return `true` if the CRC-16/CCITT-FALSE in tag 63 is correct.
    pub fn validate_crc(&self) -> bool {
        self.inner.validate_crc()
    }

    /// ISO 3166-1 alpha-2 country code from tag 58 (e.g. `"TH"`, `"VN"`).
    pub fn country_code(&self) -> Option<String> {
        self.inner.country_code().map(str::to_string)
    }

    /// ISO 4217 numeric currency code from tag 53 (e.g. `"704"` for VND).
    pub fn currency_code(&self) -> Option<String> {
        self.inner.currency_code().map(str::to_string)
    }

    /// The original raw payload string.
    pub fn payload(&self) -> String {
        self.inner.payload().to_string()
    }
}

/// Parse a QR payload without CRC validation.
#[uniffi::export]
pub fn parse_qr(payload: String) -> Result<Arc<EmvcoQr>, EmvcoError> {
    let inner = emvco_core::EmvcoQr::parse(&payload).map_err(EmvcoError::from)?;
    Ok(Arc::new(EmvcoQr { inner }))
}

/// Parse a QR payload and validate CRC-16/CCITT-FALSE (tag 63).
#[uniffi::export]
pub fn parse_qr_strict(payload: String) -> Result<Arc<EmvcoQr>, EmvcoError> {
    let inner = emvco_core::EmvcoQr::parse_strict(&payload).map_err(EmvcoError::from)?;
    Ok(Arc::new(EmvcoQr { inner }))
}
