//! The view mark (PLAN-class-layer piece 5; SPEC 7): an argument of a function descriptor may carry
//! `"view": true`. Only the value `true` is allowed; anything else is `E_SCHEMA`, as any bad member of an
//! argument declaration is. The mark is inside the descriptor, so a function that uses it has its
//! own hash; no existing hash changes. The member name `view` is provisional.
//!
//! These tests need no vendored spec vectors: the older descriptors they check are written out with
//! the hashes the spec's function vectors give them.

use datumesh_core::json::{self, Value};
use datumesh_core::{sha256_hex, ErrorCode, FunctionDescriptor};

fn parse(text: &str) -> Value {
    json::parse(text.as_bytes()).unwrap()
}

fn from(text: &str) -> datumesh_core::Result<FunctionDescriptor> {
    FunctionDescriptor::from_json(text.as_bytes())
}

fn code(text: &str) -> ErrorCode {
    match from(text) {
        Ok(_) => panic!("accepted: {text}"),
        Err(e) => e.code(),
    }
}

/// A stored function of a month-end date and a company key, with `date_member` as the text of the
/// `date` argument's declaration and `company_member` as that of `company`'s.
fn descriptor(date_member: &str, company_member: &str) -> String {
    format!(
        r#"{{"code":{{"body":"","lang":"stored"}},"inputs":[],"signature":{{"args":{{"company":{company_member},"date":{date_member}}},"order":["company","date"],"returns":{{"type":"number","unit":"1"}}}}}}"#
    )
}

const DATE: &str = r#"{"type":"date","valid":true}"#;
const DATE_VIEW: &str = r#"{"type":"date","valid":true,"view":true}"#;
const COMPANY: &str = r#"{"type":"string","valid":false}"#;

#[test]
fn a_view_argument_is_accepted_and_prints_back_as_given() {
    let text = descriptor(DATE_VIEW, COMPANY);
    let d = from(&text).unwrap();
    // The canonical bytes are the input's (members sorted: `valid` before `view`).
    assert_eq!(String::from_utf8(d.canonical()).unwrap(), text);
    assert_eq!(d.hash(), sha256_hex(text.as_bytes()));
    // And through the value form.
    let again = FunctionDescriptor::from_value(&d.to_value()).unwrap();
    assert_eq!(again.canonical(), d.canonical());
    assert_eq!(again.hash(), d.hash());
}

#[test]
fn the_mark_is_part_of_the_hash() {
    let plain = from(&descriptor(DATE, COMPANY)).unwrap();
    let marked = from(&descriptor(DATE_VIEW, COMPANY)).unwrap();
    let other = from(&descriptor(DATE, r#"{"type":"string","valid":false,"view":true}"#)).unwrap();
    assert_ne!(plain.hash(), marked.hash());
    assert_ne!(plain.hash(), other.hash());
    // Which argument carries it matters.
    assert_ne!(marked.hash(), other.hash());
    assert_ne!(plain.canonical(), marked.canonical());
}

#[test]
fn the_mark_is_allowed_on_every_kind_of_argument() {
    for (ty, extra) in [
        (r#""type":"string","valid":false"#, ""),
        (r#""type":"string","valid":true"#, ""),
        (r#""type":"date","valid":true"#, ""),
        (r#""type":"instant","valid":true"#, ""),
        (r#""type":"year","valid":true"#, ""),
        (r#""type":"month","valid":true"#, ""),
        (r#""type":"number","unit":"1","valid":false"#, ""),
        (r#""type":"integer","valid":false"#, ""),
        (r#""type":"boolean","valid":false"#, ""),
        (r#""type":"string","classes":["a.example.org/account"],"valid":false"#, ""),
        (r#""type":"string","key_normalisation":"upper_ascii","valid":false"#, ""),
        (r#""type":"date","valid":true,"default":"asof""#, ""),
        (r#""type":"string","default":"main","valid":false"#, ""),
    ] {
        let member = format!(r#"{{{ty},"view":true{extra}}}"#);
        // Written with its members in the order JCS gives them, so the canonical bytes equal the input.
        let v = parse(&member);
        let text = descriptor(&String::from_utf8(v.to_jcs()).unwrap(), COMPANY);
        let d = from(&text).unwrap_or_else(|e| panic!("{member}: {e:?}"));
        assert_eq!(String::from_utf8(d.canonical()).unwrap(), text, "{member}");
    }
}

#[test]
fn a_view_argument_may_have_a_default_as_well() {
    // 'An argument's default, if both exist': both are in the descriptor and both are hashed.
    let both = descriptor(r#"{"default":"asof","type":"date","valid":true,"view":true}"#, COMPANY);
    let only_default = descriptor(r#"{"default":"asof","type":"date","valid":true}"#, COMPANY);
    let only_view = descriptor(DATE_VIEW, COMPANY);
    let hashes = [from(&both).unwrap().hash(), from(&only_default).unwrap().hash(), from(&only_view).unwrap().hash()];
    assert_ne!(hashes[0], hashes[1]);
    assert_ne!(hashes[0], hashes[2]);
    assert_ne!(hashes[1], hashes[2]);
}

#[test]
fn only_the_value_true_is_allowed() {
    for bad in ["false", r#""true""#, r#""view""#, "1", "0", "null", "[]", "[true]", "{}", r#"{"view":true}"#] {
        let text = descriptor(&format!(r#"{{"type":"date","valid":true,"view":{bad}}}"#), COMPANY);
        assert_eq!(code(&text), ErrorCode::Schema, "view: {bad}");
    }
}

#[test]
fn view_false_is_not_a_spelling_of_absent() {
    // 'absent otherwise': an optional member is absent rather than false (as for `final`, 16.1).
    let text = descriptor(r#"{"type":"date","valid":false,"view":false}"#, COMPANY);
    assert_eq!(code(&text), ErrorCode::Schema);
}

#[test]
fn the_mark_is_a_member_of_an_argument_and_of_nothing_else() {
    // On the return type, the signature, the code or the descriptor: the member is unknown there.
    let on_returns = r#"{"code":{"body":"","lang":"stored"},"inputs":[],"signature":{"args":{},"returns":{"type":"number","unit":"1","view":true}}}"#;
    assert_eq!(code(on_returns), ErrorCode::Schema);
    let on_signature =
        r#"{"code":{"body":"","lang":"stored"},"inputs":[],"signature":{"args":{},"returns":"string","view":true}}"#;
    assert_eq!(code(on_signature), ErrorCode::Schema);
    let on_top =
        r#"{"code":{"body":"","lang":"stored"},"inputs":[],"signature":{"args":{},"returns":"string"},"view":true}"#;
    assert_eq!(code(on_top), ErrorCode::Schema);
    // Another unknown member beside a good mark is still the same schema error.
    let text = descriptor(r#"{"type":"date","valid":true,"view":true,"lens":true}"#, COMPANY);
    assert_eq!(code(&text), ErrorCode::Schema);
}

#[test]
fn a_formula_function_may_use_the_mark_too() {
    let text = r#"{"code":{"body":"a.example.org/b(date: date)\n","lang":"formula"},"inputs":["a.example.org/b"],"signature":{"args":{"date":{"type":"date","valid":true,"view":true}},"order":["date"],"returns":{"type":"number","unit":"1"}}}"#;
    let d = from(text).unwrap();
    assert_eq!(String::from_utf8(d.canonical()).unwrap(), text);
}

#[test]
fn no_existing_hash_changes() {
    // 7: 'no hash of any existing descriptor changes'. Three of the spec's function vectors, with
    // the hashes the vectors give.
    for (text, sha) in [
        (
            r#"{"code":{"body":"","lang":"stored"},"inputs":[],"signature":{"args":{"base":{"type":"string","valid":false},"date":{"type":"date","valid":true},"quote":{"type":"string","valid":false}},"returns":{"type":"number","unit":{"of":{"arg":"quote"},"per":{"arg":"base"}}}}}"#,
            "7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80",
        ),
        (
            r#"{"code":{"body":"if n < 2 then n else math.example.net/fib(n: n - 1) + math.example.net/fib(n: n - 2)\n","lang":"formula"},"inputs":["math.example.net/fib"],"signature":{"args":{"n":{"type":"number","unit":"1","valid":false}},"order":["n"],"returns":{"type":"number","unit":"1"}}}"#,
            "57d53ffeba8da488066cf64fd2d71e870dd661845e11cd2cee006145ab033516",
        ),
        (
            r#"{"code":{"body":"","lang":"stored"},"inputs":[],"signature":{"args":{"kind":{"default":"main","type":"string","valid":false},"subject":{"type":"string","valid":false}},"order":["subject","kind"],"returns":"string"}}"#,
            "77575d6379c49481ec759d06fbd200b5642858edf4a1d3ee76593671409beb2a",
        ),
    ] {
        let d = from(text).unwrap();
        assert_eq!(d.hash(), sha256_hex(text.as_bytes()));
        assert_eq!(d.hash(), sha, "{text}");
        assert_eq!(String::from_utf8(d.canonical()).unwrap(), text);
    }
}
