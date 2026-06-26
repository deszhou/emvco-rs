use crate::{
    crc,
    error::EmvcoError,
    tlv::{self, TlvTag},
};

/// A parsed EMVCo Merchant-Presented QR payload.
///
/// Construct via [`EmvcoQr::parse`] (lenient) or [`EmvcoQr::parse_strict`]
/// (validates CRC-16/CCITT-FALSE).
pub struct EmvcoQr {
    payload: String,
    tags: Vec<TlvTag>,
}

impl EmvcoQr {
    /// Parse the raw QR payload string without validating the CRC.
    ///
    /// Sub-tags inside Merchant Account Info fields (tags 26–51) are decoded
    /// recursively.
    pub fn parse(payload: &str) -> Result<Self, EmvcoError> {
        if payload.is_empty() {
            return Err(EmvcoError::InvalidPayload {
                reason: "payload is empty".into(),
            });
        }
        let tags = tlv::decode_recursive(payload)?;
        Ok(Self {
            payload: payload.to_string(),
            tags,
        })
    }

    /// Parse and then verify the CRC-16/CCITT-FALSE in tag 63.
    ///
    /// Returns [`EmvcoError::CrcMismatch`] if the tag is absent or incorrect.
    pub fn parse_strict(payload: &str) -> Result<Self, EmvcoError> {
        let qr = Self::parse(payload)?;
        if !qr.validate_crc() {
            let actual = qr.get_tag_value("63").unwrap_or("").to_string();
            let expected = computed_crc(payload);
            return Err(EmvcoError::CrcMismatch { expected, actual });
        }
        Ok(qr)
    }

    /// Return `true` if the CRC tag (63) matches the computed CRC-16/CCITT-FALSE.
    pub fn validate_crc(&self) -> bool {
        let Some(stored) = self.get_tag_value("63") else {
            return false;
        };
        // The CRC covers the entire payload up to (but not including) the 4-digit
        // CRC value. The payload ends with "6304XXXX", so strip the last 4 chars.
        if self.payload.len() < 4 {
            return false;
        }
        let without_crc = &self.payload[..self.payload.len() - 4];
        let computed = crc::checksum(without_crc);
        computed.eq_ignore_ascii_case(stored)
    }

    /// Look up a top-level tag by its 2-char id.
    pub fn get_tag(&self, id: &str) -> Option<&TlvTag> {
        tlv::get(&self.tags, id)
    }

    /// Return the value of a top-level tag.
    pub fn get_tag_value(&self, id: &str) -> Option<&str> {
        tlv::get_value(&self.tags, id)
    }

    /// Return the value of a sub-tag inside a parent tag.
    pub fn get_sub_value(&self, id: &str, sub_id: &str) -> Option<&str> {
        tlv::get_sub_value(&self.tags, id, sub_id)
    }

    /// All top-level tags (sub-tags are accessible via each tag's `sub_tags` field).
    pub fn tags(&self) -> &[TlvTag] {
        &self.tags
    }

    /// The original raw payload string.
    pub fn payload(&self) -> &str {
        &self.payload
    }

    /// ISO 3166-1 alpha-2 country code from tag 58 (e.g. `"TH"`, `"VN"`).
    pub fn country_code(&self) -> Option<&str> {
        self.get_tag_value("58")
    }

    /// ISO 4217 numeric currency code from tag 53 (e.g. `"764"` for THB).
    pub fn currency_code(&self) -> Option<&str> {
        self.get_tag_value("53")
    }
}

/// Compute the expected CRC for `payload` (strips the last 4 chars = the CRC
/// value, then hashes the remainder).
fn computed_crc(payload: &str) -> String {
    if payload.len() >= 8 {
        crc::checksum(&payload[..payload.len() - 4])
    } else {
        String::new()
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // Full PromptPay AnyID QR from DESIGN2.md — used as a real-world parse target.
    const ANYID_QR: &str =
        "00020101021129370016A0000006770101110113006681222333353037645802TH63041DCF";

    #[test]
    fn parse_anyid_qr() {
        let qr = EmvcoQr::parse(ANYID_QR).unwrap();
        assert_eq!(qr.get_tag_value("00"), Some("01"));
        assert_eq!(qr.get_tag_value("58"), Some("TH"));
        assert_eq!(qr.get_tag_value("53"), Some("764"));
        assert_eq!(qr.country_code(), Some("TH"));
        assert_eq!(qr.currency_code(), Some("764"));
    }

    #[test]
    fn validate_crc_passes_on_valid_payload() {
        let qr = EmvcoQr::parse(ANYID_QR).unwrap();
        assert!(qr.validate_crc());
    }

    #[test]
    fn validate_crc_fails_on_tampered_payload() {
        // Change one character in the body
        let tampered = ANYID_QR.replace("006681222333", "006681222334");
        let qr = EmvcoQr::parse(&tampered).unwrap();
        assert!(!qr.validate_crc());
    }

    #[test]
    fn parse_strict_rejects_bad_crc() {
        let tampered = ANYID_QR.replace("1DCF", "FFFF");
        assert!(matches!(
            EmvcoQr::parse_strict(&tampered),
            Err(EmvcoError::CrcMismatch { .. })
        ));
    }

    #[test]
    fn parse_strict_accepts_valid_payload() {
        assert!(EmvcoQr::parse_strict(ANYID_QR).is_ok());
    }

    #[test]
    fn parse_empty_payload_errors() {
        assert!(matches!(
            EmvcoQr::parse(""),
            Err(EmvcoError::InvalidPayload { .. })
        ));
    }

    #[test]
    fn get_sub_value_for_mai_tag() {
        let qr = EmvcoQr::parse(ANYID_QR).unwrap();
        // Tag 29, sub 00 should be the PromptPay AID
        assert_eq!(qr.get_sub_value("29", "00"), Some("A000000677010111"));
    }
}
