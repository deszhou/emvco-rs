/// CRC-16/CCITT-FALSE: polynomial 0x1021, init 0xFFFF, no input/output reflection,
/// XOR-out 0x0000.
///
/// **NOT** CRC-16/XMODEM (which uses init 0x0000).
///
/// Verification anchors (from real PromptPay QR data — do NOT change):
/// - PromptPay AnyID payload ending in `5802TH6304` → CRC bytes `1DCF`
/// - TrueMoney payload ending in `5802TH6304`       → CRC bytes `7C0F`
pub fn crc16_ccitt_false(data: &str) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for byte in data.bytes() {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Return the CRC-16/CCITT-FALSE of `payload` as a 4-character uppercase hex string.
pub fn checksum(payload: &str) -> String {
    format!("{:04X}", crc16_ccitt_false(payload))
}

/// Append `<crc_tag_id>04<checksum>` to `payload` and return the result.
///
/// The CRC covers `payload + crc_tag_id + "04"` but **not** the 4-digit CRC
/// value itself, per the EMVCo MPMQR specification.
///
/// For standard EMVCo QR, `crc_tag_id` is always `"63"`.
pub fn with_crc_tag(payload: &str, crc_tag_id: &str) -> String {
    // prefix = "<tag_id>04"  (tag id + length "04" = 4 hex chars follow)
    let prefix = format!("{crc_tag_id}04");
    let crc = checksum(&format!("{payload}{prefix}"));
    format!("{payload}{prefix}{crc}")
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// PromptPay AnyID vector from DESIGN2.md.
    /// Full payload: 00020101021129370016A0000006770101110113006681222333353037645802TH63041DCF
    /// CRC input  : 00020101021129370016A0000006770101110113006681222333353037645802TH6304
    #[test]
    fn crc_promptpay_anyid_vector() {
        let input = "00020101021129370016A0000006770101110113006681222333353037645802TH6304";
        assert_eq!(checksum(input), "1DCF");
    }

    /// TrueMoney vector from DESIGN2.md.
    /// Full payload: 00020101021129390016A000000677010111031514000080111111153037645802TH63047C0F
    /// CRC input  : 00020101021129390016A000000677010111031514000080111111153037645802TH6304
    #[test]
    fn crc_truemoney_vector() {
        let input = "00020101021129390016A000000677010111031514000080111111153037645802TH6304";
        assert_eq!(checksum(input), "7C0F");
    }

    #[test]
    fn with_crc_tag_appends_correctly() {
        let payload = "000201";
        let result = with_crc_tag(payload, "63");
        // Must end with "6304" + 4 hex chars
        assert!(result.starts_with(payload));
        assert_eq!(&result[result.len() - 8..result.len() - 4], "6304");
        // The appended CRC must verify
        let without_crc = &result[..result.len() - 4];
        let expected = checksum(without_crc);
        assert_eq!(&result[result.len() - 4..], expected);
    }

    #[test]
    fn xmodem_is_different() {
        // Confirm XMODEM (init=0) would give a different result, ruling out confusion.
        // XMODEM of the AnyID input would NOT be 0x1DCF.
        let input = "00020101021129370016A0000006770101110113006681222333353037645802TH6304";
        let ccitt_false = crc16_ccitt_false(input);
        // Compute XMODEM manually for comparison
        let mut xmodem: u16 = 0x0000; // init=0
        for byte in input.bytes() {
            xmodem ^= (byte as u16) << 8;
            for _ in 0..8 {
                if xmodem & 0x8000 != 0 {
                    xmodem = (xmodem << 1) ^ 0x1021;
                } else {
                    xmodem <<= 1;
                }
            }
        }
        assert_eq!(ccitt_false, 0x1DCF);
        assert_ne!(
            xmodem, 0x1DCF,
            "XMODEM and CCITT-FALSE must differ on this input"
        );
    }
}
