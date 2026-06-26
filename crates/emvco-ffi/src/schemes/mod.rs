//! Scheme detection.
//!
//! Per-scheme generate/validate are intentionally **not** exported here: the
//! corresponding `emvco_core` functions are still template shells (`todo!()`),
//! so this crate only surfaces the working detection API until they land.

/// Detect the first matching scheme and return its id (e.g. `"vn.vietqr"`).
///
/// Returns `None` if no registered scheme recognises the payload.
/// FFI-safe: `dyn Scheme` never crosses the boundary.
#[uniffi::export]
pub fn detect_scheme_id(payload: String) -> Option<String> {
    emvco_core::detect_scheme_id(&payload)
}

/// Detect all matching schemes and return their ids.
#[uniffi::export]
pub fn detect_all_scheme_ids(payload: String) -> Vec<String> {
    emvco_core::detect_all_scheme_ids(&payload)
}
