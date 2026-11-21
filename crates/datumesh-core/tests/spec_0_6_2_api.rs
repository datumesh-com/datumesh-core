//! spec-0.6.2 through the library API, by hand-made cases (the vectors are `spec_0_6_2_vectors.rs`):
//!
//! * units (7.1, units.md): the literals `shares` and `pure`, a rate per `shares`, and a
//!   whole-unit argument reference taking a resolved rate `<of>/<per>`;
//! * the `public:<https URL>` licence (8.1, 512 characters in all), tier 2 in 8.5 with the
//!   byte-greatest rule, and entitlement `open` (10.3).

mod common;

use common::*;
use datumesh_core::lexical::{check_licence, is_literal_unit};
use datumesh_core::{
    inherit_licence, resolved_unit_value, Declaration, Declarations, ErrorCode, FunctionDescriptor, LicenceReason,
};

// ---- units ----

#[test]
fn shares_and_pure_are_literal_units() {
    for u in ["shares", "pure", "count", "1"] {
        assert!(is_literal_unit(u), "{u}");
    }
    for u in ["share", "Shares", "PURE", "Pure", "USD/shares", "shares/shares", "pure/shares", ""] {
        assert!(!is_literal_unit(u), "{u:?}");
    }
}

fn descriptor(returns_unit: &str, args: &str) -> String {
    format!(
        r#"{{"code":{{"body":"","lang":"stored"}},"inputs":[],"signature":{{"args":{{{args}}},"returns":{{"type":"number","unit":{returns_unit}}}}}}}"#
    )
}

fn code_of(returns_unit: &str) -> Result<(), ErrorCode> {
    let d = descriptor(returns_unit, r#""date":{"type":"date","valid":true}"#);
    FunctionDescriptor::from_json(d.as_bytes()).map(|_| ()).map_err(|e| e.code())
}

#[test]
fn a_rate_may_be_per_shares_and_nothing_else_new() {
    assert_eq!(code_of(r#"{"of":"USD","per":"shares"}"#), Ok(()));
    assert_eq!(code_of(r#""shares""#), Ok(()));
    assert_eq!(code_of(r#""pure""#), Ok(()));
    for bad in [
        r#"{"of":"shares","per":"USD"}"#,
        r#"{"of":"pure","per":"USD"}"#,
        r#"{"of":"USD","per":"pure"}"#,
        r#"{"of":"USD","per":"count"}"#,
        r#"{"of":"USD","per":"index:2015=100"}"#,
        r#"{"of":"shares","per":"shares"}"#,
        r#""USD/shares""#,
        r#""Shares""#,
    ] {
        assert_eq!(code_of(bad), Err(ErrorCode::CanonUnit), "{bad}");
    }
}

fn resolve(returns_unit: &str, arg_value: &str) -> Result<Option<String>, ErrorCode> {
    let d = descriptor(returns_unit, r#""date":{"type":"date","valid":true},"unit":{"type":"string","valid":false}"#);
    let f = FunctionDescriptor::from_json(d.as_bytes()).unwrap();
    let cell = format!(
        r#"{{"args":{{"date":{{"type":"date","value":"2025-12-31"}},"unit":{{"type":"string","value":"{arg_value}"}}}},"fn":"margin","fn_hash":"{}","ns":"data.example.org"}}"#,
        f.hash()
    );
    let (dv, cv) = (parse(&d), parse(&cell));
    resolved_unit_value(&dv, &cv).map_err(|e| e.code())
}

#[test]
fn a_whole_unit_argument_may_take_a_resolved_rate() {
    let arg = r#"{"arg":"unit"}"#;
    for (value, want) in [
        ("USD/shares", "USD/shares"),
        ("EUR/USD", "EUR/USD"),
        ("shares", "shares"),
        ("pure", "pure"),
        ("percent", "percent"),
        // A listed literal that contains a slash is a literal, not split.
        ("m/s", "m/s"),
        ("km/h", "km/h"),
    ] {
        assert_eq!(resolve(arg, value).unwrap().as_deref(), Some(want), "{value}");
    }
    for bad in [
        "USD/count",
        "USD/pure",
        "shares/USD",
        "shares/shares",
        "pure/USD",
        "USD/",
        "/USD",
        "USD/EUR/GBP",
        "usd/shares",
        "USD/Shares",
        "USD//shares",
        "nonsense",
    ] {
        assert_eq!(resolve(arg, bad), Err(ErrorCode::CanonUnit), "{bad}");
    }
}

#[test]
fn a_rate_side_resolves_to_a_currency_or_shares_on_the_per_side_only() {
    let rate = r#"{"of":{"arg":"unit"},"per":"shares"}"#;
    assert_eq!(resolve(rate, "USD").unwrap().as_deref(), Some("USD/shares"));
    // The of side must be a currency, and not a rate or shares.
    for bad in ["shares", "pure", "USD/shares", "percent"] {
        assert_eq!(resolve(rate, bad), Err(ErrorCode::CanonUnit), "{bad}");
    }
    let per = r#"{"of":"USD","per":{"arg":"unit"}}"#;
    assert_eq!(resolve(per, "shares").unwrap().as_deref(), Some("USD/shares"));
    assert_eq!(resolve(per, "EUR").unwrap().as_deref(), Some("USD/EUR"));
    for bad in ["pure", "count", "USD/shares", "percent"] {
        assert_eq!(resolve(per, bad), Err(ErrorCode::CanonUnit), "{bad}");
    }
}

#[test]
fn a_literal_return_unit_resolves_to_itself() {
    assert_eq!(resolve(r#""pure""#, "USD").unwrap().as_deref(), Some("pure"));
    assert_eq!(resolve(r#""shares""#, "USD").unwrap().as_deref(), Some("shares"));
    assert_eq!(resolve(r#"{"of":"USD","per":"shares"}"#, "USD").unwrap().as_deref(), Some("USD/shares"));
}

// ---- the public: licence ----

const SEC: &str = "public:https://www.sec.gov/privacy";
const TREASURY: &str = "public:https://home.treasury.gov/privacy-policy-and-legal-notices-and-more";
const FN: &str = "calc.example.net/convert";
const ISSUED: &str = "2024-03-16T09:00:00.000000Z";

fn inherit(ls: &[&str]) -> (Option<String>, &'static str) {
    let r = inherit_licence(ls, None, FN, ISSUED, "CC-BY-4.0");
    (r.licence, r.reason.as_str())
}

#[test]
fn the_public_licence_grammar() {
    for ok in [SEC, TREASURY, "public:https://a", "public:https://a.example/x?y=1#z"] {
        check_licence(ok, "$").unwrap_or_else(|e| panic!("{ok}: {e}"));
    }
    for bad in [
        "public:",
        "public:http://www.sec.gov/privacy",
        "public:CC0-1.0",
        "public:public:https://www.sec.gov/privacy",
        "public: https://www.sec.gov/privacy",
        "public:https://www.sec.gov/pri vacy",
        "public:https://",
        "public:https://www.sec.gov/privé",
        "Public:https://www.sec.gov/privacy",
        "PUBLIC:https://www.sec.gov/privacy",
        " public:https://www.sec.gov/privacy",
    ] {
        assert_eq!(check_licence(bad, "$").unwrap_err().code(), ErrorCode::CanonLicence, "{bad:?}");
    }
    // A bare https URL is still a URL, and an SPDX identifier is still one.
    check_licence("https://www.sec.gov/privacy", "$").unwrap();
    check_licence("CC-BY-4.0", "$").unwrap();
}

#[test]
fn the_public_licence_limit_is_512_characters_in_all() {
    let prefix = "public:https://a.example/";
    let exact = format!("{prefix}{}", "x".repeat(512 - prefix.len()));
    assert_eq!(exact.len(), 512);
    check_licence(&exact, "$").unwrap();
    let long = format!("{exact}x");
    assert_eq!(check_licence(&long, "$").unwrap_err().code(), ErrorCode::CanonLimit);
}

#[test]
fn public_information_is_tier_2_and_open() {
    // Alone, and twice: open, no declaration.
    assert_eq!(inherit(&[SEC]), (Some(SEC.into()), "open"));
    assert_eq!(inherit(&[SEC, SEC]), (Some(SEC.into()), "open"));
    // Different public licences: the byte-greatest, in either order.
    assert_eq!(inherit(&[SEC, TREASURY]), (Some(SEC.into()), "open"));
    assert_eq!(inherit(&[TREASURY, SEC]), (Some(SEC.into()), "open"));
    // Below attribution, above public domain.
    assert_eq!(inherit(&[SEC, "CC-BY-4.0"]), (Some("CC-BY-4.0".into()), "open"));
    assert_eq!(inherit(&[SEC, TREASURY, "CC-BY-4.0"]), (Some("CC-BY-4.0".into()), "open"));
    assert_eq!(inherit(&[SEC, "CC0-1.0"]), (Some(SEC.into()), "open"));
    assert_eq!(inherit(&[TREASURY, "PDDL-1.0", SEC]), (Some(SEC.into()), "open"));
    // Open, not share-alike: share-alike wins, and a public licence does not conflict with it.
    assert_eq!(inherit(&[SEC, "CC-BY-SA-4.0"]), (Some("CC-BY-SA-4.0".into()), "open"));
    // Several share-alike identifiers still conflict.
    let r = inherit_licence([SEC, "CC-BY-SA-4.0", "ODbL-1.0"], None, FN, ISSUED, "CC-BY-4.0");
    assert_eq!((r.licence, r.reason), (None, LicenceReason::ShareAlikeConflict));
}

#[test]
fn a_restricted_input_still_needs_a_declaration_beside_public_information() {
    let r = inherit_licence([SEC, "Proprietary-X"], None, FN, ISSUED, "CC-BY-4.0");
    assert_eq!((r.licence, r.reason), (None, LicenceReason::NotDeclared));
    let mut d = Declarations::new();
    d.insert(FN, Declaration::new("Proprietary-X", "2024-01-01T00:00:00.000000Z", None).unwrap()).unwrap();
    let r = inherit_licence([SEC, "Proprietary-X"], Some(&d), FN, ISSUED, "CC-BY-4.0");
    assert_eq!((r.licence.as_deref(), r.reason), (Some("Proprietary-X"), LicenceReason::Declared));
}

#[test]
fn a_public_licence_compares_byte_for_byte() {
    let lower = "public:https://www.sec.gov/Privacy";
    // 'P' (0x50) < 'p' (0x70): the lower-case path is the greater.
    assert_eq!(inherit(&[lower, SEC]), (Some(SEC.into()), "open"));
    assert_eq!(inherit(&[SEC, lower]), (Some(SEC.into()), "open"));
}
