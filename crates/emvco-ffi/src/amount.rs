//! Fixed-point monetary amount and currency for FFI.

/// ISO 4217 currency — mirrors [`emvco_core::Currency`].
#[derive(uniffi::Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Vnd,
    Thb,
    Idr,
    Brl,
    Sgd,
    Php,
}

impl From<emvco_core::Currency> for Currency {
    fn from(c: emvco_core::Currency) -> Self {
        match c {
            emvco_core::Currency::Vnd => Self::Vnd,
            emvco_core::Currency::Thb => Self::Thb,
            emvco_core::Currency::Idr => Self::Idr,
            emvco_core::Currency::Brl => Self::Brl,
            emvco_core::Currency::Sgd => Self::Sgd,
            emvco_core::Currency::Php => Self::Php,
        }
    }
}

impl From<Currency> for emvco_core::Currency {
    fn from(c: Currency) -> Self {
        match c {
            Currency::Vnd => Self::Vnd,
            Currency::Thb => Self::Thb,
            Currency::Idr => Self::Idr,
            Currency::Brl => Self::Brl,
            Currency::Sgd => Self::Sgd,
            Currency::Php => Self::Php,
        }
    }
}

/// Fixed-point monetary amount.
///
/// `minor_units` is the amount in the smallest currency unit (e.g. satang for
/// THB, đồng for VND). Never use floating-point for money.
#[derive(uniffi::Record, Debug, Clone, Copy)]
pub struct Amount {
    pub minor_units: u64,
    pub currency: Currency,
}

impl From<emvco_core::Amount> for Amount {
    fn from(a: emvco_core::Amount) -> Self {
        Self {
            minor_units: a.minor_units(),
            currency: a.currency().into(),
        }
    }
}

impl From<Amount> for emvco_core::Amount {
    fn from(a: Amount) -> Self {
        emvco_core::Amount::from_minor_units(a.minor_units, a.currency.into())
    }
}
