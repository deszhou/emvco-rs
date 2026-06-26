/// A single TLV (Tag-Length-Value) field as used in EMVCo Merchant-Presented QR.
///
/// Each field occupies `2 + 2 + length` ASCII characters in the wire format:
/// `<tag:2><length:2><value:N>`.
#[derive(Debug, Clone, PartialEq)]
pub struct TlvTag {
    /// 2-char ASCII tag identifier, e.g. `"00"`, `"38"`.
    pub id: String,
    /// Byte-count of `value` (= `value.len()`).
    pub length: usize,
    /// Raw string value.
    pub value: String,
    /// Decoded sub-tags (only populated after `decode_recursive`).
    pub sub_tags: Vec<TlvTag>,
}

impl TlvTag {
    /// Construct a leaf tag from a plain string value.
    pub fn new(id: impl Into<String>, value: impl Into<String>) -> Self {
        let value = value.into();
        let length = value.len();
        Self {
            id: id.into(),
            length,
            value,
            sub_tags: Vec::new(),
        }
    }

    /// Construct a container tag whose value is the encoding of `sub_tags`.
    ///
    /// # Errors
    ///
    /// Returns [`EmvcoError::InvalidPayload`] if the encoded sub-tags exceed the
    /// 99-character limit imposed by the 2-digit EMVCo length field.
    pub fn with_sub_tags(
        id: impl Into<String>,
        sub_tags: Vec<TlvTag>,
    ) -> Result<Self, crate::error::EmvcoError> {
        let value = encode(&sub_tags)?;
        let length = value.len();
        Ok(Self {
            id: id.into(),
            length,
            value,
            sub_tags,
        })
    }
}

/// Decode a flat TLV wire string into a list of [`TlvTag`]s.
///
/// Sub-tags are **not** recursively decoded; each tag's `sub_tags` is empty.
/// Use [`decode_recursive`] to also parse Merchant Account Info sub-tags.
pub fn decode(payload: &str) -> Result<Vec<TlvTag>, crate::error::EmvcoError> {
    use crate::error::EmvcoError;

    // Index over bytes so a multi-byte UTF-8 character (e.g. in a merchant name)
    // can never trigger a panic from slicing on a non-char boundary. Each field
    // slice is validated back into `&str` via `from_utf8`, returning an error
    // instead of crashing when a length lands mid-character.
    let bytes = payload.as_bytes();
    let mut tags = Vec::new();
    let mut idx = 0;

    while idx < bytes.len() {
        // Need at least 4 bytes: 2-byte id + 2-byte length.
        if idx + 4 > bytes.len() {
            return Err(EmvcoError::InvalidLength { pos: idx });
        }

        let id = std::str::from_utf8(&bytes[idx..idx + 2])
            .map_err(|_| EmvcoError::InvalidLength { pos: idx })?;

        let length = std::str::from_utf8(&bytes[idx + 2..idx + 4])
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or(EmvcoError::InvalidLength { pos: idx + 2 })?;

        let value_start = idx + 4;
        let value_end = value_start + length;

        if value_end > bytes.len() {
            return Err(EmvcoError::InvalidLength { pos: idx + 2 });
        }

        let value = std::str::from_utf8(&bytes[value_start..value_end]).map_err(|_| {
            EmvcoError::InvalidPayload {
                reason: format!("tag {id} value is not valid UTF-8"),
            }
        })?;

        tags.push(TlvTag {
            id: id.to_string(),
            length,
            value: value.to_string(),
            sub_tags: Vec::new(),
        });

        idx = value_end;
    }

    Ok(tags)
}

/// Decode a TLV wire string, **recursively** parsing sub-tags for:
/// - Merchant Account Info fields (tags 26–51)
/// - Additional Data Field Template (tag 62)
/// - Merchant Information Language Template (tag 64)
///
/// Sub-tag decoding failures are silently ignored — those values are left as
/// plain strings.
pub fn decode_recursive(payload: &str) -> Result<Vec<TlvTag>, crate::error::EmvcoError> {
    let mut tags = decode(payload)?;
    for tag in &mut tags {
        let should_recurse = tag
            .id
            .parse::<u8>()
            .is_ok_and(|n| (26..=51).contains(&n) || n == 62 || n == 64);
        if should_recurse {
            if let Ok(sub) = decode(&tag.value) {
                if !sub.is_empty() {
                    tag.sub_tags = sub;
                }
            }
        }
    }
    Ok(tags)
}

/// Encode a slice of [`TlvTag`]s into a TLV wire string.
///
/// If a tag has `sub_tags`, they are re-encoded recursively and used as the
/// value (the stored `tag.value` is ignored).
///
/// # Errors
///
/// Returns [`EmvcoError::InvalidPayload`] if any field's value length exceeds
/// 99, which cannot be represented by the 2-digit EMVCo length field.
pub fn encode(tags: &[TlvTag]) -> Result<String, crate::error::EmvcoError> {
    use std::fmt::Write;

    let mut out = String::new();
    for tag in tags {
        let value = if tag.sub_tags.is_empty() {
            tag.value.clone()
        } else {
            encode(&tag.sub_tags)?
        };

        if value.len() > 99 {
            return Err(crate::error::EmvcoError::InvalidPayload {
                reason: format!(
                    "tag {} value length {} exceeds the 2-digit EMVCo limit of 99",
                    tag.id,
                    value.len()
                ),
            });
        }

        out.push_str(&tag.id);
        // `write!` into a String is infallible; length is already bounded to 99.
        let _ = write!(out, "{:02}", value.len());
        out.push_str(&value);
    }
    Ok(out)
}

/// Find a tag by id in a flat slice; returns `None` if absent.
pub fn get<'a>(tags: &'a [TlvTag], id: &str) -> Option<&'a TlvTag> {
    tags.iter().find(|t| t.id == id)
}

/// Return the value of a tag by id; `None` if absent.
pub fn get_value<'a>(tags: &'a [TlvTag], id: &str) -> Option<&'a str> {
    get(tags, id).map(|t| t.value.as_str())
}

/// Return the value of a sub-tag inside a parent tag; `None` if either absent.
pub fn get_sub_value<'a>(tags: &'a [TlvTag], id: &str, sub_id: &str) -> Option<&'a str> {
    let parent = get(tags, id)?;
    get_value(&parent.sub_tags, sub_id)
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_single_tag() {
        let tags = decode("000201").unwrap();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].id, "00");
        assert_eq!(tags[0].length, 2);
        assert_eq!(tags[0].value, "01");
    }

    #[test]
    fn decode_multiple_tags() {
        let tags = decode("000201010211").unwrap();
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].id, "00");
        assert_eq!(tags[0].value, "01");
        assert_eq!(tags[1].id, "01");
        assert_eq!(tags[1].value, "11");
    }

    #[test]
    fn decode_invalid_length_field() {
        // "00" + "ZZ" (non-numeric length)
        assert!(decode("00ZZ01").is_err());
    }

    #[test]
    fn decode_value_overrun() {
        // length=99 but only 2 chars available
        assert!(decode("009901").is_err());
    }

    #[test]
    fn decode_multibyte_utf8_value() {
        // Tag 59 value "café" is 5 bytes (é = 2 bytes); length field "05".
        let tags = decode("5905café").unwrap();
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].id, "59");
        assert_eq!(tags[0].value, "café");
    }

    #[test]
    fn decode_length_splitting_utf8_char_errors() {
        // length=04 would cut the 2-byte 'é' in half — must return Err, not panic.
        assert!(decode("5904café").is_err());
    }

    #[test]
    fn encode_rejects_value_longer_than_99() {
        let tag = TlvTag::new("59", "a".repeat(100));
        assert!(encode(std::slice::from_ref(&tag)).is_err());
    }

    #[test]
    fn encode_roundtrip() {
        // Valid TLV: 00=01, 01=11, 53=764, 58=VN
        let original = "00020101021153037645802VN";
        let tags = decode(original).unwrap();
        assert_eq!(encode(&tags).unwrap(), original);
    }

    #[test]
    fn with_sub_tags_encodes_value() {
        let sub = vec![TlvTag::new("00", "A000000727")];
        let parent = TlvTag::with_sub_tags("38", sub.clone()).unwrap();
        assert_eq!(parent.value, encode(&sub).unwrap());
        assert_eq!(parent.length, parent.value.len());
    }

    #[test]
    fn get_value_and_sub_value() {
        let inner = vec![TlvTag::new("00", "GUID"), TlvTag::new("01", "123456")];
        let outer = vec![TlvTag::with_sub_tags("38", inner).unwrap()];
        assert_eq!(get_sub_value(&outer, "38", "00"), Some("GUID"));
        assert_eq!(get_sub_value(&outer, "38", "01"), Some("123456"));
        assert_eq!(get_sub_value(&outer, "38", "99"), None);
        assert_eq!(get_value(&outer, "99"), None);
    }

    #[test]
    fn decode_recursive_parses_mai() {
        // Tag 38 value contains sub-TLV; tag 53 value "704" must not be parsed as sub-TLV.
        // Build manually instead to avoid crafting an invalid TLV string
        let sub = vec![TlvTag::new("00", "GUID")];
        let tags = vec![
            TlvTag::with_sub_tags("38", sub).unwrap(),
            TlvTag::new("53", "704"),
        ];
        let wire = encode(&tags).unwrap();
        let decoded = decode_recursive(&wire).unwrap();
        // Tag 38 sub-tags should be populated
        assert!(!decoded[0].sub_tags.is_empty());
        // Tag 53 sub-tags must remain empty
        assert!(decoded[1].sub_tags.is_empty());
    }
}
