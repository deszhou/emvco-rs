# emvco-rs

EMVCo **Merchant-Presented QR** (MPM) codec in Rust: a single zero-dependency
core compiled to native, WebAssembly, and mobile via [UniFFI](https://mozilla.github.io/uniffi-rs/)
(Swift / Kotlin).

Parsing is TLV + CRC-16/CCITT-FALSE; monetary amounts are fixed-point
(`minor_units` + currency, never `f64`). Schemes are the organizing axis — one
country may carry several schemes.

## Status

Early development — the public API is not stable. The core parser, CRC, fixed-point
`Amount`, and **scheme detection** are implemented and tested. Per-scheme
`generate` / `validate` are currently **template shells** (`todo!()`) and are not
exported through the bindings yet.

## Schemes

Target countries / schemes (currencies in `Currency`): 🇻🇳 Vietnam VietQR,
🇹🇭 Thailand PromptPay, 🇮🇩 Indonesia QRIS, 🇧🇷 Brazil PIX, 🇸🇬 Singapore SGQR
(🇵🇭 Philippines QR Ph reserved, not implemented).

Detection is live via `detect_scheme_id` / `detect_all_scheme_ids`, returning the
matched id (e.g. `"vn.vietqr"`, `"th.promptpay.anyid"`) without exposing internals.
Matchers exist for VietQR (tag 38), PromptPay AnyID (tag 29), PromptPay BillPayment
(tag 30), and TrueMoney; their `generate` / `validate` bodies are still shells.

Country modules are feature-gated (`default = ["vn"]`; `full` enables all). Adding
a scheme = one module + one registry line + a feature gate; workspace members never change.

## Bindings surface (works today)

Both `emvco-ffi` (UniFFI) and `emvco-wasm` (wasm-bindgen) expose only the working
core API:

- `EmvcoQr.parse` / `parse_strict`, tag/sub-tag reads, `validate_crc`,
  `country_code`, `currency_code`, `payload`
- `detect_scheme_id` / `detect_all_scheme_ids`
- shared types: `Amount`, `Currency`, `EmvcoError`

## Testing

- **Core unit tests** — TLV (incl. UTF-8 safety), CRC, `Amount`. The CRC is anchored
  to real vectors (`…5802TH6304` → `1DCF`, a TrueMoney payload → `7C0F`).

## Build & test

```bash
make ci          # fmt + clippy + test + doctest + FFI-boundary check
make ci-full     # + wasm build
make wasm        # build the wasm32 target
make bindings    # generate Swift / Kotlin bindings
```

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT) at your option.
