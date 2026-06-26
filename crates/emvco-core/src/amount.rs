use crate::error::EmvcoError;

/// ISO 4217 currencies supported by this library.
///
/// VND has zero decimal places; all others use two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    /// Vietnamese Dong — numeric 704, exponent 0 (VietQR).
    Vnd,
    /// Thai Baht — numeric 764, exponent 2 (PromptPay).
    Thb,
    /// Indonesian Rupiah — numeric 360, exponent 2 (QRIS).
    Idr,
    /// Brazilian Real — numeric 986, exponent 2 (PIX).
    Brl,
    /// Singapore Dollar — numeric 702, exponent 2 (SGQR).
    Sgd,
    /// Philippine Peso — numeric 608, exponent 2 (reserved — QR Ph not implemented).
    Php,
}

impl Currency {
    /// ISO 4217 numeric code string (written into EMVCo tag 53).
    pub fn numeric_code(self) -> &'static str {
        match self {
            Self::Vnd => "704",
            Self::Thb => "764",
            Self::Idr => "360",
            Self::Brl => "986",
            Self::Sgd => "702",
            Self::Php => "608",
        }
    }

    /// Number of decimal places (scale exponent).
    ///
    /// VND = 0 (dong is not subdivided); all others = 2.
    pub fn exponent(self) -> u32 {
        match self {
            Self::Vnd => 0,
            _ => 2,
        }
    }

    /// Parse from ISO 4217 numeric code string; returns `None` for unknown codes.
    pub fn from_numeric_code(code: &str) -> Option<Self> {
        match code {
            "704" => Some(Self::Vnd),
            "764" => Some(Self::Thb),
            "360" => Some(Self::Idr),
            "986" => Some(Self::Brl),
            "702" => Some(Self::Sgd),
            "608" => Some(Self::Php),
            _ => None,
        }
    }
}

/// Fixed-point monetary amount. **No `f64` is ever used for money.**
///
/// `minor_units` is the amount in the smallest currency unit (e.g. satang for
/// THB, đồng for VND). The field is private so the only way to construct an
/// `Amount` is through [`Amount::from_minor_units`] or
/// [`Amount::from_major_str`], both of which enforce invariants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Amount {
    minor_units: u64,
    currency: Currency,
}

impl Amount {
    /// Construct from minor units directly. Always succeeds because `u64` is
    /// non-negative and bounded.
    pub const fn from_minor_units(minor_units: u64, currency: Currency) -> Self {
        Self {
            minor_units,
            currency,
        }
    }

    /// Parse from a major-unit decimal string (e.g. `"30.00"` for THB,
    /// `"50000"` for VND).
    ///
    /// # Errors
    ///
    /// Returns [`EmvcoError::InvalidAmount`] when:
    /// - The string is empty or negative (starts with `-`).
    /// - It contains non-digit characters (other than a single `.`).
    /// - The fractional part has more digits than `currency.exponent()`.
    /// - VND (exponent = 0) has any fractional part at all.
    /// - A trailing decimal point with no fractional digits (e.g. `"30."`).
    /// - The value overflows `u64`.
    pub fn from_major_str(s: &str, currency: Currency) -> Result<Self, EmvcoError> {
        let err = |reason: &str| EmvcoError::InvalidAmount {
            reason: reason.into(),
        };

        if s.is_empty() {
            return Err(err("empty string"));
        }
        if s.starts_with('-') {
            return Err(err("negative amounts are not allowed"));
        }

        let exp = currency.exponent();

        let minor_units = match s.split_once('.') {
            Some((int_part, frac_part)) => {
                if exp == 0 {
                    return Err(EmvcoError::InvalidAmount {
                        reason: format!(
                            "{:?} has exponent 0 — fractional amounts are not allowed",
                            currency
                        ),
                    });
                }
                if frac_part.is_empty() {
                    return Err(err("trailing decimal point with no fractional digits"));
                }
                if frac_part.len() > exp as usize {
                    return Err(EmvcoError::InvalidAmount {
                        reason: format!(
                            "too many decimal places: got {}, max {}",
                            frac_part.len(),
                            exp
                        ),
                    });
                }
                if !int_part.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(err("non-digit character in integer part"));
                }
                if !frac_part.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(err("non-digit character in fractional part"));
                }

                let pad = exp as usize - frac_part.len();
                let frac_padded = format!("{}{}", frac_part, "0".repeat(pad));

                let int_val: u64 = int_part
                    .parse()
                    .map_err(|_| err("integer part overflows u64"))?;
                let frac_val: u64 = frac_padded
                    .parse()
                    .map_err(|_| err("fractional part overflows u64"))?;
                let scale = 10u64.pow(exp);

                int_val
                    .checked_mul(scale)
                    .and_then(|v| v.checked_add(frac_val))
                    .ok_or_else(|| err("overflow computing minor units"))?
            }
            None => {
                // No decimal point.
                if !s.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(err("non-digit character"));
                }
                let int_val: u64 = s.parse().map_err(|_| err("value overflows u64"))?;
                let scale = 10u64.pow(exp);
                int_val
                    .checked_mul(scale)
                    .ok_or_else(|| err("overflow scaling to minor units"))?
            }
        };

        Ok(Self {
            minor_units,
            currency,
        })
    }

    /// Amount in the smallest currency unit.
    pub fn minor_units(self) -> u64 {
        self.minor_units
    }

    /// The currency this amount is denominated in.
    pub fn currency(self) -> Currency {
        self.currency
    }

    /// Format as the EMVCo tag-54 string.
    ///
    /// THB 3000 minor → `"30.00"`;  VND 50000 minor → `"50000"`.
    pub fn to_tag54(self) -> String {
        let exp = self.currency.exponent();
        if exp == 0 {
            self.minor_units.to_string()
        } else {
            let scale = 10u64.pow(exp);
            let int_part = self.minor_units / scale;
            let frac_part = self.minor_units % scale;
            format!("{int_part}.{frac_part:0>width$}", width = exp as usize)
        }
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_major_str_thb() {
        let a = Amount::from_major_str("30.00", Currency::Thb).unwrap();
        assert_eq!(a.minor_units(), 3000);
        assert_eq!(a.to_tag54(), "30.00");
    }

    #[test]
    fn from_major_str_thb_single_decimal() {
        let a = Amount::from_major_str("30.5", Currency::Thb).unwrap();
        assert_eq!(a.minor_units(), 3050);
        assert_eq!(a.to_tag54(), "30.50");
    }

    #[test]
    fn from_major_str_vnd_integer() {
        let a = Amount::from_major_str("50000", Currency::Vnd).unwrap();
        assert_eq!(a.minor_units(), 50000);
        assert_eq!(a.to_tag54(), "50000");
    }

    #[test]
    fn from_minor_units_always_valid() {
        let a = Amount::from_minor_units(9999, Currency::Thb);
        assert_eq!(a.to_tag54(), "99.99");
    }

    #[test]
    fn rejects_negative() {
        assert!(Amount::from_major_str("-1", Currency::Thb).is_err());
    }

    #[test]
    fn rejects_empty() {
        assert!(Amount::from_major_str("", Currency::Thb).is_err());
    }

    #[test]
    fn rejects_vnd_fractional() {
        assert!(Amount::from_major_str("100.5", Currency::Vnd).is_err());
    }

    #[test]
    fn rejects_too_many_decimals() {
        assert!(Amount::from_major_str("30.001", Currency::Thb).is_err());
    }

    #[test]
    fn rejects_trailing_dot() {
        assert!(Amount::from_major_str("30.", Currency::Thb).is_err());
    }

    #[test]
    fn rejects_non_digit() {
        assert!(Amount::from_major_str("abc", Currency::Thb).is_err());
        assert!(Amount::from_major_str("1x.00", Currency::Thb).is_err());
    }

    #[test]
    fn currency_numeric_codes() {
        assert_eq!(Currency::Thb.numeric_code(), "764");
        assert_eq!(Currency::Vnd.numeric_code(), "704");
        assert_eq!(Currency::Php.numeric_code(), "608");
    }
}
