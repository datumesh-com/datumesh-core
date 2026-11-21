//! `shares` is a unit (units.md 2.3), and on a rate's `per` side it is held as
//! `RateSide::Currency("shares")`; it is never a convertible currency. Every place that needs a
//! currency code refuses it: the currency table, the `of` side of a rate, an argument that
//! resolves into an `of` side or into a whole-unit rate form, and a payment quote's currency.

mod common;

use common::*;
use datumesh_core::lexical::{is_currency, is_literal_unit};
use datumesh_core::{check_answer, resolved_unit_value, ErrorCode, FunctionDescriptor, Keys, Request};

fn descriptor(returns_unit: &str) -> String {
    format!(
        r#"{{"code":{{"body":"","lang":"stored"}},"inputs":[],"signature":{{"args":{{"date":{{"type":"date","valid":true}},"unit":{{"type":"string","valid":false}}}},"returns":{{"type":"number","unit":{returns_unit}}}}}}}"#
    )
}

fn code_of(returns_unit: &str) -> Result<(), ErrorCode> {
    FunctionDescriptor::from_json(descriptor(returns_unit).as_bytes()).map(|_| ()).map_err(|e| e.code())
}

fn resolve(returns_unit: &str, arg_value: &str) -> Result<Option<String>, ErrorCode> {
    let d = descriptor(returns_unit);
    let f = FunctionDescriptor::from_json(d.as_bytes()).unwrap();
    let cell = format!(
        r#"{{"args":{{"date":{{"type":"date","value":"2025-12-31"}},"unit":{{"type":"string","value":"{arg_value}"}}}},"fn":"margin","fn_hash":"{}","ns":"data.example.org"}}"#,
        f.hash()
    );
    resolved_unit_value(&parse(&d), &parse(&cell)).map_err(|e| e.code())
}

#[test]
fn shares_is_not_in_the_currency_table() {
    for s in ["shares", "Shares", "SHARES", "share", "pure", "count"] {
        assert!(!is_currency(s), "{s}");
    }
    // It is a unit, though, and a currency is a unit.
    assert!(is_literal_unit("shares"));
    assert!(is_currency("USD"));
}

#[test]
fn shares_on_the_of_side_of_a_rate_is_e_canon_unit() {
    for bad in [
        r#"{"of":"shares","per":"USD"}"#,
        r#"{"of":"shares","per":"shares"}"#,
        r#"{"of":"shares","per":"EUR"}"#,
        r#"{"of":"Shares","per":"USD"}"#,
    ] {
        assert_eq!(code_of(bad), Err(ErrorCode::CanonUnit), "{bad}");
    }
    // The per side alone may be shares.
    assert_eq!(code_of(r#"{"of":"USD","per":"shares"}"#), Ok(()));
}

#[test]
fn substituting_shares_into_an_of_reference_is_e_canon_unit() {
    let of_arg = r#"{"of":{"arg":"unit"},"per":"shares"}"#;
    let of_arg_usd = r#"{"of":{"arg":"unit"},"per":"USD"}"#;
    assert_eq!(resolve(of_arg, "USD").unwrap().as_deref(), Some("USD/shares"));
    for tmpl in [of_arg, of_arg_usd] {
        for bad in ["shares", "Shares", "SHARES"] {
            assert_eq!(resolve(tmpl, bad), Err(ErrorCode::CanonUnit), "{tmpl} <- {bad}");
        }
    }
    // The per side takes it, and only as the exact literal.
    let per_arg = r#"{"of":"USD","per":{"arg":"unit"}}"#;
    assert_eq!(resolve(per_arg, "shares").unwrap().as_deref(), Some("USD/shares"));
    assert_eq!(resolve(per_arg, "Shares"), Err(ErrorCode::CanonUnit));
}

#[test]
fn a_resolved_rate_form_with_shares_as_the_of_side_is_e_canon_unit() {
    let arg = r#"{"arg":"unit"}"#;
    for bad in ["shares/USD", "shares/shares", "shares/EUR", "Shares/USD"] {
        assert_eq!(resolve(arg, bad), Err(ErrorCode::CanonUnit), "{bad}");
    }
    assert_eq!(resolve(arg, "USD/shares").unwrap().as_deref(), Some("USD/shares"));
}

#[test]
fn a_rate_side_that_is_a_whole_rate_or_shares_stays_refused_in_a_rate() {
    // An argument may not smuggle `shares` as a currency by way of a rate nested in a side.
    let per_arg = r#"{"of":"USD","per":{"arg":"unit"}}"#;
    for bad in ["USD/shares", "shares/shares"] {
        assert_eq!(resolve(per_arg, bad), Err(ErrorCode::CanonUnit), "{bad}");
    }
}

#[test]
fn a_quote_in_shares_is_not_a_payment_currency() {
    let request = Request::new(&"f".repeat(64), None).unwrap();
    let body = |currency: &str| {
        format!(
            r#"{{"outcome":"payment_required","quote":{{"amount":"1","authorise":"https://x.example.org/pay","currency":"{currency}"}}}}"#
        )
    };
    assert!(check_answer(402, body("EUR").as_bytes(), &Keys::new(), &request).is_ok());
    for bad in ["shares", "Shares", "pure"] {
        let e = check_answer(402, body(bad).as_bytes(), &Keys::new(), &request).unwrap_err();
        assert_eq!(e.code(), ErrorCode::Envelope, "{bad}");
    }
}
