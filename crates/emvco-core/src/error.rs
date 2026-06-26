/// All errors produced by `emvco-core`.
///
/// Implemented by hand (`Display` + `std::error::Error`) — no `thiserror` or
/// any other runtime dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmvcoError {
    /// Payload is structurally malformed (not TLV-decodable).
    InvalidPayload { reason: String },

    /// TLV length field could not be parsed as a number.
    InvalidLength { pos: usize },

    /// CRC tag 63 does not match computed CRC-16/CCITT-FALSE.
    CrcMismatch { expected: String, actual: String },

    /// A tag that is mandatory for a given scheme is absent.
    MissingRequiredTag { tag_id: String },

    /// A tag is present but its value is outside the allowed set.
    InvalidTagValue { tag_id: String, value: String },

    /// Payload does not match any registered scheme.
    UnsupportedScheme { hint: String },

    /// Amount string violates fixed-point rules (see `Amount::from_major_str`).
    InvalidAmount { reason: String },
}

impl core::fmt::Display for EmvcoError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
            Self::UnsupportedScheme { hint } => {
                write!(f, "unsupported or unrecognised scheme: {hint}")
            }
            Self::InvalidAmount { reason } => write!(f, "invalid amount: {reason}"),
        }
    }
}

impl std::error::Error for EmvcoError {}
