//! Thailand payment schemes.
//!
//! | Scheme | Module | Status |
//! |--------|--------|--------|
//! | PromptPay AnyID (Tag 29) | `promptpay::anyid` | Implemented — KAT locked |
//! | PromptPay BillPayment (Tag 30) | `promptpay::billpayment` | Implemented — KAT pending |
//! | TrueMoney wallet | `truemoney::generate` | Implemented — KAT locked |
//! | PromptPay SlipVerify | — | Reserved — spec detail needed |

pub mod promptpay;
pub mod truemoney;
