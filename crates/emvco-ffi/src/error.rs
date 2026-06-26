//! FFI-safe error type — mirrors [`emvco_core::EmvcoError`].
//!
//! `pos` is `u64` instead of `usize` because UniFFI does not support
//! pointer-sized integers across the FFI boundary.

#[derive(uniffi::Error, Debug)]
pub enum EmvcoError {
    InvalidPayload { reason: String },
    InvalidLength { pos: u64 },
    CrcMismatch { expected: String, actual: String },
    MissingRequiredTag { tag_id: String },
    InvalidTagValue { tag_id: String, value: String },
    UnsupportedScheme { hint: String },
    InvalidAmount { reason: String },
}

impl std::fmt::Display for EmvcoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPayload { reason } => write!(f, "invalid payload: {reason}"),
            Self::InvalidLength { pos } => {
                write!(f, "invalid TLV length field at byte position {pos}")
            }
            Self::CrcMismatch { expected, actual } => {
                write!(f, "CRC mismatch — expected {expected}, got {actual}")
            }
            Self::MissingRequiredTag { tag_id } => {
                write!(f, "missing required tag: {tag_id}")
            }
            Self::InvalidTagValue { tag_id, value } => {
                write!(f, "invalid value for tag {tag_id}: {value:?}")
            }
            Self::UnsupportedScheme { hint } => write!(f, "unsupported scheme: {hint}"),
            Self::InvalidAmount { reason } => write!(f, "invalid amount: {reason}"),
        }
    }
}

impl std::error::Error for EmvcoError {}

impl From<emvco_core::EmvcoError> for EmvcoError {
    fn from(e: emvco_core::EmvcoError) -> Self {
        match e {
            emvco_core::EmvcoError::InvalidPayload { reason } => Self::InvalidPayload { reason },
            emvco_core::EmvcoError::InvalidLength { pos } => {
                Self::InvalidLength { pos: pos as u64 }
            }
            emvco_core::EmvcoError::CrcMismatch { expected, actual } => {
                Self::CrcMismatch { expected, actual }
            }
            emvco_core::EmvcoError::MissingRequiredTag { tag_id } => {
                Self::MissingRequiredTag { tag_id }
            }
            emvco_core::EmvcoError::InvalidTagValue { tag_id, value } => {
                Self::InvalidTagValue { tag_id, value }
            }
            emvco_core::EmvcoError::UnsupportedScheme { hint } => Self::UnsupportedScheme { hint },
            emvco_core::EmvcoError::InvalidAmount { reason } => Self::InvalidAmount { reason },
        }
    }
}
