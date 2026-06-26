// ── EMVCo MPMQR top-level tag IDs ────────────────────────────────────────────

/// Tag 00 — Payload Format Indicator (always "01").
pub const TAG_PAYLOAD_FORMAT: &str = "00";

/// Tag 01 — Point of Initiation Method ("11" static / "12" dynamic).
pub const TAG_INITIATION_METHOD: &str = "01";

/// Tag 52 — Merchant Category Code (ISO 18245).
pub const TAG_MERCHANT_CATEGORY: &str = "52";

/// Tag 53 — Transaction Currency (ISO 4217 numeric).
pub const TAG_CURRENCY: &str = "53";

/// Tag 54 — Transaction Amount (decimal string).
pub const TAG_AMOUNT: &str = "54";

/// Tag 58 — Country Code (ISO 3166-1 alpha-2).
pub const TAG_COUNTRY: &str = "58";

/// Tag 59 — Merchant Name.
pub const TAG_MERCHANT_NAME: &str = "59";

/// Tag 60 — Merchant City.
pub const TAG_MERCHANT_CITY: &str = "60";

/// Tag 62 — Additional Data Field Template.
pub const TAG_ADDITIONAL_DATA: &str = "62";

/// Tag 63 — CRC-16/CCITT-FALSE, 4 uppercase hex digits.
pub const TAG_CRC: &str = "63";

// ── Merchant Account Info tag assignments (26–51) ────────────────────────────

/// Tag 29 — PromptPay P2P (Thailand).
pub const TAG_MAI_PROMPTPAY_P2P: &str = "29";

/// Tag 30 — PromptPay Bill Payment (Thailand).
pub const TAG_MAI_PROMPTPAY_BILL: &str = "30";

/// Tag 33 — BCEL OneProof (Cambodia).
pub const TAG_MAI_BCEL: &str = "33";

/// Tag 38 — VietQR / NAPAS (Vietnam).
pub const TAG_MAI_VIETQR: &str = "38";

// ── Initiation method values ──────────────────────────────────────────────────

/// Static QR — amount not encoded in the QR.
pub const INITIATION_STATIC: &str = "11";

/// Dynamic QR — amount encoded in tag 54.
pub const INITIATION_DYNAMIC: &str = "12";

// ── Payload format ────────────────────────────────────────────────────────────

pub const PAYLOAD_FORMAT_V1: &str = "01";

// ── ISO 4217 numeric currency codes ──────────────────────────────────────────

pub const CURRENCY_VND: &str = "704"; // Vietnamese Dong (VietQR)
pub const CURRENCY_THB: &str = "764"; // Thai Baht (PromptPay)
pub const CURRENCY_IDR: &str = "360"; // Indonesian Rupiah (QRIS)
pub const CURRENCY_BRL: &str = "986"; // Brazilian Real (PIX)
pub const CURRENCY_SGD: &str = "702"; // Singapore Dollar (SGQR)
pub const CURRENCY_PHP: &str = "608"; // Philippine Peso (reserved — QR Ph not implemented)

// ── ISO 3166-1 alpha-2 country codes ─────────────────────────────────────────

pub const COUNTRY_VN: &str = "VN";
pub const COUNTRY_TH: &str = "TH";
pub const COUNTRY_ID: &str = "ID";
pub const COUNTRY_BR: &str = "BR";
pub const COUNTRY_SG: &str = "SG";
pub const COUNTRY_PH: &str = "PH"; // reserved — QR Ph not implemented

// ── Scheme GUIDs (sub-tag 00 of Merchant Account Info) ───────────────────────

/// NAPAS VietQR AID.
pub const GUID_VIETQR: &str = "A000000727";

/// PromptPay P2P AID.
pub const GUID_PROMPTPAY_P2P: &str = "A000000677010111";

/// PromptPay Bill Payment AID.
pub const GUID_PROMPTPAY_BILL: &str = "A000000677010112";
