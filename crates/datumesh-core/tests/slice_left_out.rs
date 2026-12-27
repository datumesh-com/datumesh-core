//! 25 Dec 2026, track 7 (class layer, provisional): a slice page may carry `left_out` (SPEC 5.6, the table row and "A slice
//! of a computed function"): for a slice of a computed function, how many of the cells in the page's range gave no member
//! and why. An object with exactly `count` (an integer of at least 1) and `reasons` (an object from a code to an integer of
//! at least 1, the values adding up to `count`); absent when none. A page may have no member and a `next`. A slice with an
//! open argument that declares no `extent` is `bad_request` with `E_FORMULA_UNBOUNDED` and an optional `detail` (a string of
//! at most 1024 bytes). Written before the code; the cases that need it fail until then.
//!
//! The page is built here, signed with a key of the test's own (no vector file is needed): `Answer::page` writes it, the
//! test adds `left_out` to the JSON, and `check_slice_answer` reads it back.
//!
//! The typed API is core's: `SlicePage::left_out` (`Option<LeftOut {count, reasons}>`), `with_left_out`, `LeftOut::new`,
//! `Answer::unbounded_slice`, `is_unbounded_slice`, `unbounded_detail`.
//!
//! Core cannot tell a slice of a stored function from a computed one: `check_slice_answer` has the slice object and the
//! request, not the function's descriptor, so "`left_out` on a slice of a stored function is `E_ENVELOPE`" is a rule of the
//! mesh (and of a client that holds the descriptor), not testable here. No test for it.
#![cfg(feature = "sign")]

use datumesh_core::json::{self, Value};
use datumesh_core::{
    check_slice_answer, lexical, Answer, Arg, Cell, ErrorCode, Keys, LeftOut, ReceiptBuilder, Scalar, SigningKey,
    Slice, SlicePage, SliceRequest, TrustLabel, Type,
};

const HOST: &str = "rates.example.org";
const T: &str = "2026-11-15T12:00:00.000000Z";

fn key() -> SigningKey {
    SigningKey::from_seed(&[7u8; 32])
}

fn keys() -> Keys {
    let k = key();
    let doc = Value::Object(vec![
        ("host".into(), Value::String(HOST.into())),
        (
            "keys".into(),
            Value::Array(vec![Value::Object(vec![
                ("alg".into(), Value::String("ed25519".into())),
                ("id".into(), Value::String(k.key_id().to_string())),
                ("public".into(), Value::String(lexical::to_hex(&k.public_key()))),
                ("valid_from".into(), Value::String("2026-01-01T00:00:00.000000Z".into())),
            ])]),
        ),
        ("proto".into(), Value::String("datumesh/1".into())),
    ])
    .to_jcs();
    let mut out = Keys::new();
    out.insert_response(HOST, 200, Some(&doc));
    out
}

fn slice() -> Slice {
    Slice::from_value(
        &json::parse(
            format!(r#"{{"args":{{"line":"*"}},"fn":"bs","fn_hash":"{}","ns":"{HOST}"}}"#, "a".repeat(64)).as_bytes(),
        )
        .unwrap(),
    )
    .unwrap()
}

fn member(line: &str) -> Answer {
    let cell = Cell {
        ns: HOST.into(),
        fn_name: "bs".into(),
        fn_hash: "a".repeat(64),
        args: [("line".to_string(), Arg::Value(Scalar::from_lexical(Type::String, line).unwrap()))]
            .into_iter()
            .collect(),
    };
    let r = ReceiptBuilder::new()
        .cell(cell)
        .value(Scalar::from_lexical(Type::Number, "1").unwrap())
        .valid(Default::default())
        .asof(T)
        .tx(T)
        .issued(T)
        .publisher(HOST)
        .signer_host(HOST)
        .licence("CC0-1.0")
        .summary("Synthetic test data.")
        .sign(&key())
        .unwrap();
    Answer::ok(r, TrustLabel::Primary)
}

fn request() -> SliceRequest {
    SliceRequest::new(slice().id(), None).unwrap()
}

/// The JSON of a page of the given lines, with `next` when given.
fn page(lines: &[&str], next: Option<&str>) -> Value {
    let members = lines.iter().map(|l| member(l)).collect();
    let a = Answer::page(SlicePage::new(slice(), members, next.map(String::from)));
    json::parse(&a.to_json()).unwrap()
}

fn with(v: &Value, k: &str, x: Value) -> Value {
    let Value::Object(m) = v else { panic!() };
    let mut m: Vec<(String, Value)> = m.iter().filter(|(n, _)| n != k).cloned().collect();
    m.push((k.to_string(), x));
    Value::Object(m)
}

fn om(text: &str) -> Value {
    json::parse(text.as_bytes()).unwrap()
}

fn check(v: &Value) -> Result<Answer, datumesh_core::Error> {
    check_slice_answer(200, &v.to_jcs(), &keys(), &request())
}

const NEXT: &str = "https://rates.example.org/slice/x?limit=2&after=00";

// ---- accepted, handed on, written back -----------------------------------------------------------------------------

#[test]
fn a_page_with_left_out_is_accepted_handed_on_and_written_back_the_same() {
    let o = om(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":1,"E_FORMULA_DIV_ZERO":1}}"#);
    let body = with(&page(&["a", "b"], Some(NEXT)), "left_out", o);
    let a = check(&body).unwrap_or_else(|e| panic!("{e}"));
    let p = a.page.as_ref().expect("a page");
    let o = p.left_out.as_ref().expect("handed on by the page type");
    assert_eq!(o.count, 2);
    assert_eq!(o.reasons.get("E_FORMULA_DIV_ZERO"), Some(&1));
    assert_eq!(o.reasons.get("E_FORMULA_ABSENT"), Some(&1));
    assert_eq!(p.members.len(), 2);
    assert_eq!(a.to_json(), body.to_jcs(), "written back with the same JCS");
}

#[test]
fn reasons_may_be_outcomes_of_5_5_as_well_as_codes() {
    let o = om(r#"{"count":3,"reasons":{"E_FORMULA_ABSENT":1,"not_covered":2}}"#);
    check(&with(&page(&["a"], None), "left_out", o)).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn a_page_with_no_member_and_a_next_is_accepted() {
    let o = om(r#"{"count":4,"reasons":{"E_FORMULA_ABSENT":4}}"#);
    let body = with(&page(&[], Some(NEXT)), "left_out", o);
    let a = check(&body).unwrap_or_else(|e| panic!("{e}"));
    let p = a.page.as_ref().unwrap();
    assert!(p.members.is_empty() && p.next.is_some());
    assert_eq!(p.left_out.as_ref().map(|o| o.count), Some(4));
    assert_eq!(a.to_json(), body.to_jcs());
}

#[test]
fn pages_without_left_out_are_unchanged() {
    for body in [page(&["a", "b"], Some(NEXT)), page(&["a"], None), page(&[], None)] {
        let a = check(&body).unwrap_or_else(|e| panic!("{e}"));
        assert!(a.page.as_ref().unwrap().left_out.is_none(), "nothing invented");
        assert_eq!(a.to_json(), body.to_jcs());
        assert!(body.get("left_out").is_none());
    }
}

#[test]
fn a_page_built_with_the_typed_api_is_written_as_the_json_form() {
    let reasons =
        [("E_FORMULA_ABSENT".to_string(), 1u64), ("E_FORMULA_DIV_ZERO".to_string(), 1u64)].into_iter().collect();
    let p = SlicePage::new(slice(), vec![member("a"), member("b")], Some(NEXT.into()))
        .with_left_out(LeftOut::new(reasons).unwrap());
    let hand = with(
        &page(&["a", "b"], Some(NEXT)),
        "left_out",
        om(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":1,"E_FORMULA_DIV_ZERO":1}}"#),
    );
    assert_eq!(Answer::page(p).to_json(), hand.to_jcs());
    assert_eq!(LeftOut::new(Default::default()).unwrap_err().code(), ErrorCode::Envelope, "no reasons");
    let zero = [("E_FORMULA_ABSENT".to_string(), 0u64)].into_iter().collect();
    assert_eq!(LeftOut::new(zero).unwrap_err().code(), ErrorCode::Envelope, "a reason of 0");
}

// ---- every malformed form is E_ENVELOPE --------------------------------------------------------------------------------

fn refused(o: &str, why: &str) {
    // The raw text of `left_out` goes into the body bytes: JCS would write 2.0 as 2 and hide the case.
    let body = with(&page(&["a"], None), "left_out", Value::String("@@RAW@@".into()));
    let bytes = String::from_utf8(body.to_jcs()).unwrap().replace("\"@@RAW@@\"", o);
    match check_slice_answer(200, bytes.as_bytes(), &keys(), &request()) {
        Err(e) => assert_eq!(e.code(), ErrorCode::Envelope, "{why}: {e}"),
        Ok(_) => panic!("{why}: accepted: {o}"),
    }
}

#[test]
fn every_malformed_left_out_is_e_envelope() {
    refused(r#"{"count":0,"reasons":{"E_FORMULA_ABSENT":0}}"#, "count 0 (absent when none)");
    refused(r#"{"count":0,"reasons":{}}"#, "count 0, no reasons");
    refused(r#"{"count":"2","reasons":{"E_FORMULA_ABSENT":2}}"#, "count a string");
    refused(r#"{"count":1.5,"reasons":{"E_FORMULA_ABSENT":1}}"#, "count not an integer");
    refused(r#"{"count":-1,"reasons":{"E_FORMULA_ABSENT":1}}"#, "count negative");
    refused(r#"{"count":2,"reasons":{}}"#, "reasons empty");
    refused(r#"{"count":2}"#, "reasons missing");
    refused(r#"{"reasons":{"E_FORMULA_ABSENT":2}}"#, "count missing");
    refused(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":1}}"#, "reasons add up to less");
    refused(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":3}}"#, "reasons add up to more");
    refused(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":2,"E_FORMULA_DIV_ZERO":0}}"#, "a reason of 0");
    refused(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":"2"}}"#, "a reason a string");
    refused(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":2.0}}"#, "a reason not an integer");
    refused(r#"{"count":2,"reasons":[2]}"#, "reasons an array");
    refused(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":2},"total":12}"#, "another member");
    refused(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":2},"detail":"x"}"#, "another member (detail)");
    refused("2", "left_out a number");
    refused("null", "left_out null");
    refused(r#"[2]"#, "left_out an array");
    refused(r#""two""#, "left_out a string");
}

#[test]
fn left_out_beside_another_unknown_member_of_the_page_is_still_refused() {
    let o = om(r#"{"count":1,"reasons":{"E_FORMULA_ABSENT":1}}"#);
    let body = with(&with(&page(&["a"], None), "left_out", o), "total", om("12"));
    assert_eq!(check(&body).unwrap_err().code(), ErrorCode::Envelope);
}

#[test]
fn left_out_on_an_answer_that_is_not_a_page_is_e_envelope() {
    // a single cell's envelope has no page: `left_out` is no member of it
    let a = member("a");
    let body =
        with(&json::parse(&a.to_json()).unwrap(), "left_out", om(r#"{"count":1,"reasons":{"E_FORMULA_ABSENT":1}}"#));
    let r = datumesh_core::check_answer(
        200,
        &body.to_jcs(),
        &keys(),
        &datumesh_core::Request::new(&a.receipt.as_ref().unwrap().cell().id(), None).unwrap(),
    );
    assert_eq!(r.unwrap_err().code(), ErrorCode::Envelope);
}

// ---- the 400 form -------------------------------------------------------------------------------------------------------

fn unbounded(detail: Option<Value>) -> Result<Answer, datumesh_core::Error> {
    let mut m = vec![
        ("error".to_string(), Value::String("E_FORMULA_UNBOUNDED".into())),
        ("outcome".to_string(), Value::String("bad_request".into())),
    ];
    if let Some(d) = detail {
        m.push(("detail".into(), d));
    }
    check_slice_answer(400, &Value::Object(m).to_jcs(), &keys(), &request())
}

#[test]
fn a_slice_with_an_argument_that_declares_no_extent_is_bad_request_e_formula_unbounded() {
    let a = unbounded(None).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(a.outcome.as_str(), "bad_request");
    assert!(a.is_unbounded_slice() && a.unbounded_detail().is_none());
    let a =
        unbounded(Some(Value::String("the argument line declares no extent".into()))).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(a.outcome.as_str(), "bad_request");
    assert_eq!(a.unbounded_detail(), Some("the argument line declares no extent"));
    // the builder writes the same body
    let built = Answer::unbounded_slice(Some("the argument line declares no extent")).unwrap();
    assert_eq!(built.to_json(), a.to_json());
    assert_eq!(Answer::unbounded_slice(None).unwrap().status(), 400);
    assert!(Answer::unbounded_slice(Some(&"x".repeat(1025))).is_err());
    // the detail is written back
    assert!(String::from_utf8(a.to_json()).unwrap().contains("declares no extent"));
    // at most 1024 bytes
    unbounded(Some(Value::String("x".repeat(1024)))).unwrap_or_else(|e| panic!("1024 bytes: {e}"));
    assert_eq!(unbounded(Some(Value::String("x".repeat(1025)))).unwrap_err().code(), ErrorCode::Envelope);
    // a string
    assert_eq!(unbounded(Some(json::parse(b"1").unwrap())).unwrap_err().code(), ErrorCode::Envelope);
}
