use std::sync::OnceLock;

use crate::qr::EmvcoQr;

/// Whether a scheme is structured as EMVCo TLV or a proprietary format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemeFamily {
    /// Standard EMVCo Merchant-Presented QR (TLV-decodable).
    Emvco,
    /// Proprietary format — raw string matching, no TLV structure assumed.
    Proprietary,
}

/// Input passed to [`Scheme::matches`].
///
/// `qr` is `Some` only if the raw string decoded as valid EMVCo TLV.
pub struct SchemeInput<'a> {
    pub raw: &'a str,
    pub qr: Option<&'a EmvcoQr>,
}

/// A payment scheme that can match, generate, and validate EMVCo (or
/// proprietary) QR payloads.
///
/// Implementors are zero-sized structs stored as `&'static dyn Scheme` in the
/// global registry — they carry no runtime state.
///
/// # FFI boundary rule
///
/// `dyn Scheme` / `&'static dyn Scheme` must **never** appear in any
/// `#[uniffi::export]` or `#[wasm_bindgen]` signature. Scheme detection is
/// surfaced to bindings only as `Option<String>` (the scheme id). See
/// [`detect_scheme_id`] and [`detect_all_scheme_ids`].
pub trait Scheme: Sync {
    /// Stable identifier, e.g. `"vn.vietqr"`, `"th.promptpay.anyid"`.
    fn id(&self) -> &'static str;
    /// ISO 3166-1 alpha-2 country code, e.g. `"VN"`, `"TH"`.
    fn country(&self) -> &'static str;
    /// Short provider name, e.g. `"NAPAS"`, `"PromptPay"`.
    fn provider(&self) -> &'static str;
    /// Whether this scheme uses standard EMVCo TLV or a proprietary format.
    fn family(&self) -> SchemeFamily;
    /// Return `true` if this scheme recognises `input`.
    fn matches(&self, input: &SchemeInput) -> bool;
}

// ── Registry ──────────────────────────────────────────────────────────────────

/// Global scheme registry, initialised once via [`OnceLock`].
///
/// Adding a new scheme: push it here behind the appropriate `#[cfg(feature)]`
/// gate. No other file needs to change.
fn registry() -> &'static [&'static dyn Scheme] {
    static REGISTRY: OnceLock<Vec<&'static dyn Scheme>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        // Use a Vec built via push so #[cfg] gates work on each item individually.
        // Clippy's vec_init_then_push lint does not apply across cfg-gated branches.
        #[allow(clippy::vec_init_then_push)]
        {
            #[allow(unused_mut)]
            let mut v: Vec<&'static dyn Scheme> = Vec::new();

            #[cfg(feature = "vn")]
            v.push(&crate::schemes::vn::vietqr::VietQr);

            #[cfg(feature = "th")]
            v.push(&crate::schemes::th::promptpay::anyid::PromptPayAnyId);

            #[cfg(feature = "th")]
            v.push(&crate::schemes::th::promptpay::billpayment::PromptPayBill);

            #[cfg(feature = "th")]
            v.push(&crate::schemes::th::truemoney::TrueMoney);

            // Reserved slots (uncomment as schemes are implemented):
            // #[cfg(feature = "ph")]
            // v.push(&crate::schemes::ph::qrph::QrPh);
            //
            // #[cfg(feature = "kh")]
            // v.push(&crate::schemes::kh::bcel::BcelOneProof);

            v
        }
    })
}

// ── Internal detection (returns trait objects — NOT for FFI) ──────────────────

/// Detect the first matching scheme for `raw`. Internal use only.
///
/// Returns `None` if no registered scheme matches.
pub(crate) fn detect_internal(raw: &str) -> Option<&'static dyn Scheme> {
    let qr = EmvcoQr::parse(raw).ok();
    let input = SchemeInput {
        raw,
        qr: qr.as_ref(),
    };
    registry().iter().copied().find(|s| s.matches(&input))
}

/// Detect all matching schemes for `raw`. Internal use only.
pub(crate) fn detect_all_internal(raw: &str) -> Vec<&'static dyn Scheme> {
    let qr = EmvcoQr::parse(raw).ok();
    let input = SchemeInput {
        raw,
        qr: qr.as_ref(),
    };
    registry()
        .iter()
        .copied()
        .filter(|s| s.matches(&input))
        .collect()
}

// ── FFI-safe detection (returns Strings only) ─────────────────────────────────

/// Detect the first matching scheme and return its [`Scheme::id`].
///
/// This is the FFI-safe version: it returns `Option<String>` rather than
/// `&dyn Scheme`, satisfying the rule that trait objects must not cross the
/// UniFFI / wasm-bindgen boundary.
pub fn detect_scheme_id(raw: &str) -> Option<String> {
    detect_internal(raw).map(|s| s.id().to_string())
}

/// Detect all matching schemes and return their [`Scheme::id`]s.
pub fn detect_all_scheme_ids(raw: &str) -> Vec<String> {
    detect_all_internal(raw)
        .iter()
        .map(|s| s.id().to_string())
        .collect()
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // VietQR-shaped payload (will be a real sample once KAT vectors are locked).
    // For now, just check the detect functions compile and run without panic.
    #[test]
    fn detect_on_empty_returns_none() {
        assert!(detect_scheme_id("").is_none());
    }

    #[test]
    fn detect_all_on_empty_returns_empty() {
        assert!(detect_all_scheme_ids("").is_empty());
    }
}
