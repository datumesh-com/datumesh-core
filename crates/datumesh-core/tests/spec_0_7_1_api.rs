//! spec-0.7.1 (datumesh-spec branch spec-0.7.1 at 0edfd28, not yet released) through the public API:
//!
//! * 10.2 appends three codes, in this order: `E_LISTED_ELSEWHERE`, `E_FILES_DOC`, `E_KEY_NOT_HELD`;
//! * 5.5 (S1, D126): a `not_covered` envelope may carry `error` `E_LISTED_ELSEWHERE` with `mesh` and `name`, both
//!   required, allowed with that code only; `mesh` is exactly the origin of `name`'s host, `https://<host>`, or for
//!   an unrooted host (2.5) a loopback origin (9.6). A verifier treats it as `E_NAME_UNBOUND`: a well-formed
//!   `not_covered`. No `error` envelope carries `E_LISTED_ELSEWHERE` or `E_KEY_NOT_HELD`; `E_FILES_DOC` is not among
//!   the codes 5.5 refuses there, so an `error` envelope may carry it, as it may `E_MESH_DOC`;
//! * 16.8 and 9.6 (S2, D127): a function answer or a find result of a listed name carries `listed` (true), `mesh`,
//!   `publisher` and `last_seen` (a date), together; `mesh` and `last_seen` are absent otherwise; a class answer is
//!   never listed. A member of a class answer, a function answer or a find result that no describe answer or find
//!   result defines is ignored; one defined for another kind is still refused; object and catalogue answers and the
//!   objects inside any answer keep their exact members;
//! * every receipt in the new vectors verifies by section 10 (verification is unchanged: a guard).
//!
//! The vectors run in `datumesh-cli/tests/conformance.rs` (the files-host kinds and `key-not-held` are skipped there,
//! with a reason); these tests exercise the same rules with edited copies of the vectors' bodies. Every expected code
//! was checked against the reference tool (tools/canon.py at 0edfd28) used as a black box. Written before the
//! implementation: they fail until the library supports spec-0.7.1.
//!
//! No new API is named here: the new codes are reached through `ErrorCode::from_code`, and an `E_LISTED_ELSEWHERE`
//! answer through `check_answer`, `Answer::to_json` (an answer checked and written back is the same envelope, as for
//! every outcome since 0.3.6) and the JSON the vectors carry, so the implementer is free in how `Answer` holds `mesh`
//! and `name`, and how `Described` and `FindResult` hold the listed members.

mod common;

use std::collections::BTreeMap;

use common::*;
use datumesh_core::json::Value;
use datumesh_core::{
    check_answer, check_batch, check_describe_with, check_find_result, check_slice_answer, verify, Answer,
    AnswerOutcome, Batch, ClassDescriptor, DescribeKind, Error, ErrorCode, FunctionDescriptor, Level, Request,
    SliceRequest,
};

const NEW_CODES: [&str; 3] = ["E_LISTED_ELSEWHERE", "E_FILES_DOC", "E_KEY_NOT_HELD"];

fn code(text: &str) -> ErrorCode {
    ErrorCode::from_code(text).unwrap_or_else(|| panic!("{text} is a code of 10.2"))
}

fn code_str(r: &Result<Answer, Error>) -> &'static str {
    match r {
        Ok(_) => "OK",
        Err(e) => e.code_str(),
    }
}

fn s(text: &str) -> Value {
    Value::String(text.to_string())
}

/// `v` with each (name, value) put in place (added when missing).
fn with(v: &Value, members: &[(&str, Value)]) -> Value {
    members.iter().fold(v.clone(), |acc, (k, x)| edit(&acc, &[*k], Some(x.clone())))
}

/// `v` without these members.
fn without(v: &Value, names: &[&str]) -> Value {
    names.iter().fold(v.clone(), |acc, k| if acc.get(k).is_some() { edit(&acc, &[*k], None) } else { acc })
}

// ---------------------------------------------------------------------------------------------
// 10.2: the three codes
// ---------------------------------------------------------------------------------------------

#[test]
fn the_three_codes_follow_the_whatif_codes_in_10_2_order() {
    let all: Vec<&str> = ErrorCode::ALL.iter().map(|c| c.as_str()).collect();
    // spec-0.7.3 appends E_CANON_INTEGER, E_CANON_YEAR and E_CANON_MONTH after these (71), so no index moves.
    assert_eq!(all.len(), 71);
    assert_eq!(
        all[63..68].to_vec(),
        vec!["E_WHATIF_UNSUPPORTED", "E_WHATIF_NO_SOLUTION", "E_LISTED_ELSEWHERE", "E_FILES_DOC", "E_KEY_NOT_HELD"]
    );
    for t in NEW_CODES {
        let c = code(t);
        assert_eq!(c.as_str(), t);
        assert_eq!(c.to_string(), t);
    }
}

#[test]
fn the_10_2_table_ends_with_them() {
    let text = std::fs::read_to_string(spec("SPEC.md")).unwrap();
    let start = text.find("### 10.2 Error codes").unwrap();
    let end = start + text[start..].find("### 10.3").unwrap();
    let table: Vec<&str> =
        text[start..end].lines().filter_map(|l| l.strip_prefix("| `E_").and_then(|r| r.split('`').next())).collect();
    assert_eq!(table[table.len() - 3..].to_vec(), vec!["LISTED_ELSEWHERE", "FILES_DOC", "KEY_NOT_HELD"]);
    let all: Vec<String> = ErrorCode::ALL.iter().map(|c| c.as_str().to_string()).collect();
    for t in &table {
        assert!(all.contains(&format!("E_{t}")), "E_{t} is an ErrorCode");
    }
}

// ---------------------------------------------------------------------------------------------
// 5.5: E_LISTED_ELSEWHERE, with mesh and name
// ---------------------------------------------------------------------------------------------

fn le() -> Value {
    vector_by_id("envelope/not-covered-listed-elsewhere")
}

/// name source.example.org/bank_rate, mesh https://source.example.org
fn le_body() -> Value {
    parse(str_of(&le(), "input"))
}

/// name source.local.invalid/bank_rate, mesh http://127.0.0.1:8081
fn unrooted_body() -> Value {
    parse(str_of(&vector_by_id("envelope/not-covered-listed-elsewhere-unrooted"), "input"))
}

fn request_of(v: &Value) -> Request {
    let r = v.get("request").unwrap();
    let q = Request::new(str_of(r, "cell_id"), r.get("asof").and_then(Value::as_str)).unwrap();
    match r.get("fn_hash").and_then(Value::as_str) {
        Some(pin) => q.with_pin(pin).unwrap(),
        None => q,
    }
}

fn answer_with(v: &Value, status: u16, body: &Value) -> Result<Answer, Error> {
    check_answer(status, &body.to_jcs(), &keys(v), &request_of(v))
}

fn answer(status: u16, body: &Value) -> Result<Answer, Error> {
    answer_with(&le(), status, body)
}

fn assert_ok(status: u16, body: &Value) -> Answer {
    answer(status, body).unwrap_or_else(|e| panic!("{} at {status}: {e}", jcs(body)))
}

fn assert_refused(status: u16, body: &Value) {
    assert_eq!(code_str(&answer(status, body)), "E_ENVELOPE", "{} at {status}", jcs(body));
}

#[test]
fn listed_elsewhere_is_a_well_formed_not_covered() {
    let a = assert_ok(404, &le_body());
    assert_eq!(a.outcome, AnswerOutcome::NotCovered);
    assert_eq!(a.error.map(ErrorCode::as_str), Some("E_LISTED_ELSEWHERE"));
    assert_eq!((a.receipt.is_none(), a.withdrawn.is_none(), a.trust, a.fault), (true, true, None, None));
    assert_eq!(a.status(), 404);
}

#[test]
fn listed_elsewhere_checked_and_written_back_is_the_same_envelope() {
    let body = le_body();
    for b in [body.clone(), unrooted_body()] {
        let a = assert_ok(404, &b);
        assert_eq!(String::from_utf8(a.to_json()).unwrap(), jcs(&b), "mesh and name are kept");
        let back = check_answer(a.status(), &a.to_json(), &keys(&le()), &request_of(&le())).unwrap();
        assert_eq!(back, a);
    }
}

#[test]
fn listed_elsewhere_is_answered_as_name_unbound_is() {
    let listed = assert_ok(404, &le_body());
    let unbound = assert_ok(404, &parse(r#"{"error":"E_NAME_UNBOUND","outcome":"not_covered"}"#));
    assert_eq!(listed.outcome, unbound.outcome);
    assert_eq!(listed.receipt, unbound.receipt);
    assert_eq!(listed.trust, unbound.trust);
    assert_eq!(listed.fault, unbound.fault);
    assert_eq!(listed.fn_hash, unbound.fn_hash);
    assert_eq!(listed.status(), unbound.status());
}

#[test]
fn listed_elsewhere_is_404_only() {
    for st in [200, 400, 403, 500, 502] {
        assert_refused(st, &le_body());
    }
}

#[test]
fn mesh_and_name_are_both_required() {
    for names in [&["mesh"][..], &["name"][..], &["mesh", "name"][..]] {
        assert_refused(404, &without(&le_body(), names));
    }
}

#[test]
fn mesh_and_name_go_with_e_listed_elsewhere_only() {
    let b = le_body();
    let extra = [("mesh", b.get("mesh").unwrap().clone()), ("name", b.get("name").unwrap().clone())];
    for (base, st) in [
        (r#"{"error":"E_NAME_UNBOUND","outcome":"not_covered"}"#, 404),
        (r#"{"error":"E_NAMESPACE_SUSPENDED","outcome":"not_covered"}"#, 404),
        (r#"{"outcome":"not_covered"}"#, 404),
        (r#"{"fault":"E_FORMULA_DIV_ZERO","outcome":"not_covered"}"#, 404),
        (r#"{"error":"E_EVAL_UNAVAILABLE","outcome":"error"}"#, 500),
        (r#"{"error":"E_PARSE_URI","outcome":"bad_request"}"#, 400),
        (r#"{"outcome":"unlicensed"}"#, 403),
        (r#"{"outcome":"rate_limited","retry_after_seconds":5}"#, 429),
    ] {
        let base = parse(base);
        assert_ok(st, &base);
        assert_refused(st, &with(&base, &extra));
    }
    for m in extra {
        assert_refused(404, &with(&parse(r#"{"error":"E_NAME_UNBOUND","outcome":"not_covered"}"#), &[m]));
    }
}

#[test]
fn listed_elsewhere_is_never_an_error_or_bad_request_code() {
    for (outcome, st) in [("error", 500), ("error", 502), ("bad_request", 400)] {
        assert_refused(st, &with(&le_body(), &[("outcome", s(outcome))]));
        assert_refused(st, &parse(&format!(r#"{{"error":"E_LISTED_ELSEWHERE","outcome":"{outcome}"}}"#)));
    }
}

#[test]
fn listed_elsewhere_not_with_a_fault_or_a_receipt() {
    assert_refused(404, &with(&le_body(), &[("fault", s("E_FORMULA_DIV_ZERO"))]));
    assert_refused(404, &parse(str_of(&vector_by_id("invalid/envelope-listed-elsewhere-with-receipt"), "input")));
}

#[test]
fn mesh_is_exactly_the_origin_of_the_names_host() {
    for mesh in [
        "https://other.example.org",
        "https://source.example.org/",
        "https://source.example.org:443",
        "https://source.example.org/bank_rate",
        "http://source.example.org",
        "HTTPS://source.example.org",
        "https://SOURCE.example.org",
        "https://example.org",
        "https://www.source.example.org",
        "http://127.0.0.1:8081",
        "http://localhost",
        "source.example.org",
        "",
    ] {
        assert_refused(404, &with(&le_body(), &[("mesh", s(mesh))]));
    }
    for mesh in ["5", "null", r#"["x"]"#] {
        assert_refused(404, &with(&le_body(), &[("mesh", parse(mesh))]));
    }
}

#[test]
fn the_names_host_is_its_first_segment() {
    let name = s("source.example.org/relay/ecb.europa.eu/fx_reference");
    assert_ok(404, &with(&le_body(), &[("name", name.clone())]));
    assert_refused(404, &with(&le_body(), &[("name", name), ("mesh", s("https://ecb.europa.eu"))]));
}

#[test]
fn mesh_follows_the_name() {
    let name = s("other.example.net/bank_rate");
    assert_ok(404, &with(&le_body(), &[("name", name.clone()), ("mesh", s("https://other.example.net"))]));
    assert_refused(404, &with(&le_body(), &[("name", name)]));
}

#[test]
fn an_unrooted_hosts_mesh_may_be_a_loopback_origin() {
    assert_ok(404, &unrooted_body());
    for mesh in [
        "https://source.local.invalid",
        "http://127.0.0.1",
        "http://127.0.0.1:8081",
        "http://[::1]",
        "http://[::1]:9",
        "http://localhost",
        "http://localhost:65535",
        "http://localhost:1",
    ] {
        assert_ok(404, &with(&unrooted_body(), &[("mesh", s(mesh))]));
    }
    for mesh in [
        "http://127.0.0.1:0",
        "http://127.0.0.1:08081",
        "http://127.0.0.1:65536",
        "http://LOCALHOST",
        "http://127.0.0.2",
        "http://127.0.0.1:8081/",
        "https://localhost",
        "https://127.0.0.1",
        "http://source.local.invalid",
        "https://other.local.invalid",
        "http://[0:0:0:0:0:0:0:1]",
    ] {
        assert_refused(404, &with(&unrooted_body(), &[("mesh", s(mesh))]));
    }
}

#[test]
fn name_is_a_full_function_name() {
    for name in
        ["source.example.org", "Bank Rate", "source.example.org/Bank_Rate", "source.example.org/", "/bank_rate", ""]
    {
        assert_refused(404, &with(&le_body(), &[("name", s(name))]));
    }
    for name in ["7", "null", r#"{"fn":"bank_rate"}"#] {
        assert_refused(404, &with(&le_body(), &[("name", parse(name))]));
    }
}

#[test]
fn listed_elsewhere_keeps_the_pin_echo() {
    let v = vector_by_id("envelope/not-covered-listed-elsewhere-pinned");
    let body = parse(str_of(&v, "input"));
    assert!(answer_with(&v, 404, &body).is_ok());
    assert_eq!(code_str(&answer_with(&v, 404, &without(&body, &["fn_hash"]))), "E_ENVELOPE");
    assert_eq!(code_str(&answer_with(&v, 404, &with(&body, &[("fn_hash", s(&"0".repeat(64)))]))), "E_ENVELOPE");
}

#[test]
fn listed_elsewhere_at_the_slice_endpoint() {
    let v = vector_by_id("envelope/slice-listed-elsewhere");
    let r = v.get("request").unwrap();
    let req = SliceRequest::new(str_of(r, "slice_id"), r.get("asof").and_then(Value::as_str)).unwrap();
    let body = parse(str_of(&v, "input"));
    let a = check_slice_answer(404, &body.to_jcs(), &keys(&v), &req).unwrap();
    assert_eq!(a.outcome, AnswerOutcome::NotCovered);
    assert_eq!(a.error.map(ErrorCode::as_str), Some("E_LISTED_ELSEWHERE"));
    assert!(a.page.is_none());
    let bad = check_slice_answer(404, &without(&body, &["mesh"]).to_jcs(), &keys(&v), &req);
    assert_eq!(code_str(&bad), "E_ENVELOPE");
}

#[test]
fn listed_elsewhere_in_a_batch_item() {
    let items = format!(
        r#"[{{"envelope":{},"status":404}},{{"envelope":{},"status":404}}]"#,
        jcs(&le_body()),
        jcs(&without(&le_body(), &["mesh"]))
    );
    let req = request_of(&le());
    let Batch::Items(got) = check_batch(200, items.as_bytes(), &keys(&le()), &[req.clone(), req]).unwrap() else {
        panic!("a 200 batch has items")
    };
    assert_eq!(got.len(), 2);
    let first = got[0].as_ref().unwrap();
    assert_eq!(
        (first.outcome, first.error.map(ErrorCode::as_str)),
        (AnswerOutcome::NotCovered, Some("E_LISTED_ELSEWHERE"))
    );
    assert_eq!(got[1].as_ref().unwrap_err().code_str(), "E_ENVELOPE");
}

#[test]
fn the_builder_makes_only_answers_that_check_back() {
    // An error envelope may carry E_FILES_DOC, never E_LISTED_ELSEWHERE or E_KEY_NOT_HELD (5.5).
    let files = Answer::error(code("E_FILES_DOC")).unwrap();
    let back = check_answer(files.status(), &files.to_json(), &keys(&le()), &request_of(&le())).unwrap();
    assert_eq!(back.error.map(ErrorCode::as_str), Some("E_FILES_DOC"));
    for t in ["E_LISTED_ELSEWHERE", "E_KEY_NOT_HELD"] {
        assert_eq!(Answer::error(code(t)).unwrap_err().code_str(), "E_ENVELOPE", "{t}");
    }
    for t in NEW_CODES {
        assert_eq!(Answer::bad_request(code(t)).unwrap_err().code_str(), "E_ENVELOPE", "{t}");
    }
    for t in ["E_FILES_DOC", "E_KEY_NOT_HELD"] {
        assert_eq!(Answer::not_covered().with_error(code(t)).unwrap_err().code_str(), "E_ENVELOPE", "{t}");
    }
    // A not_covered with E_LISTED_ELSEWHERE needs mesh and name: whatever the builder offers for it, an answer it
    // makes is one check_answer accepts back.
    if let Ok(a) = Answer::not_covered().with_error(code("E_LISTED_ELSEWHERE")) {
        let back = check_answer(a.status(), &a.to_json(), &keys(&le()), &request_of(&le()));
        assert!(back.is_ok(), "{}", String::from_utf8_lossy(&a.to_json()));
    }
}

// ---------------------------------------------------------------------------------------------
// 5.5 and 5.6: E_KEY_NOT_HELD in no protocol envelope; E_FILES_DOC may be an error envelope's code
// ---------------------------------------------------------------------------------------------

#[test]
fn key_not_held_is_carried_by_no_protocol_envelope() {
    for (body, st) in [
        (parse(r#"{"error":"E_KEY_NOT_HELD","outcome":"not_covered"}"#), 404),
        (parse(r#"{"error":"E_KEY_NOT_HELD","outcome":"error"}"#), 500),
        (parse(r#"{"error":"E_KEY_NOT_HELD","outcome":"bad_request"}"#), 400),
        (parse(str_of(&vector_by_id("key-not-held/body"), "input")), 404),
    ] {
        assert_refused(st, &body);
    }
}

#[test]
fn files_doc_is_an_error_envelopes_code_and_no_other_outcomes() {
    for st in [500, 502, 503] {
        let a = assert_ok(st, &parse(r#"{"error":"E_FILES_DOC","outcome":"error"}"#));
        assert_eq!((a.outcome, a.error.map(ErrorCode::as_str)), (AnswerOutcome::Error, Some("E_FILES_DOC")));
    }
    assert_refused(404, &parse(r#"{"error":"E_FILES_DOC","outcome":"not_covered"}"#));
    assert_refused(400, &parse(r#"{"error":"E_FILES_DOC","outcome":"bad_request"}"#));
}

// ---------------------------------------------------------------------------------------------
// 16.8: listed function answers
// ---------------------------------------------------------------------------------------------

fn held_of(v: &Value) -> BTreeMap<String, ClassDescriptor> {
    let mut held = BTreeMap::new();
    for (name, d) in v.get("classes").and_then(Value::as_object).unwrap_or(&[]) {
        held.insert(name.clone(), ClassDescriptor::from_value(d).unwrap());
    }
    held
}

fn functions_of(v: &Value) -> Vec<FunctionDescriptor> {
    match v.get("functions") {
        Some(Value::Array(a)) => a.iter().map(|f| FunctionDescriptor::from_value(f).unwrap()).collect(),
        _ => Vec::new(),
    }
}

fn describe_code(answer: &Value, held: &BTreeMap<String, ClassDescriptor>, functions: &[FunctionDescriptor]) -> String {
    match check_describe_with(&answer.to_jcs(), held, functions) {
        Ok(_) => "OK".into(),
        Err(e) => e.code_str().into(),
    }
}

fn fl() -> Value {
    vector_by_id("describe/function-listed")
}

fn fl_answer() -> Value {
    parse(str_of(&fl(), "input"))
}

/// A function answer against the held descriptor of describe/function-listed.
fn function_code(answer: &Value) -> String {
    describe_code(answer, &BTreeMap::new(), &functions_of(&fl()))
}

const LISTED: [&str; 3] = ["listed", "mesh", "last_seen"];

#[test]
fn a_listed_function_answer_passes() {
    let d = check_describe_with(&fl_answer().to_jcs(), &BTreeMap::new(), &functions_of(&fl()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(d.kind, DescribeKind::Function);
    assert_eq!(describe_code(&fl_answer(), &BTreeMap::new(), &[]), "OK", "without the held descriptor");
    assert_eq!(function_code(&without(&fl_answer(), &LISTED)), "OK", "the same name, held by the mesh");
}

#[test]
fn listed_is_true_when_present() {
    for x in ["false", r#""true""#, "1", "null", "[]", "{}"] {
        assert_eq!(function_code(&with(&fl_answer(), &[("listed", parse(x))])), "E_DESCRIBE", "{x}");
    }
}

#[test]
fn the_four_listed_members_go_together() {
    for m in ["listed", "mesh", "publisher", "last_seen"] {
        assert_eq!(function_code(&without(&fl_answer(), &[m])), "E_DESCRIBE", "{m}");
    }
    let held = without(&fl_answer(), &LISTED);
    for m in ["mesh", "last_seen"] {
        let x = fl_answer().get(m).unwrap().clone();
        assert_eq!(function_code(&with(&held, &[(m, x)])), "E_DESCRIBE", "{m} without listed");
    }
}

#[test]
fn a_listed_answers_mesh_is_the_origin_of_the_host_of_fn() {
    for mesh in [
        "https://other.example.org",
        "https://source.example.org/",
        "http://source.example.org",
        "https://source.example.org:443",
        "http://127.0.0.1:8081",
        "",
    ] {
        assert_eq!(function_code(&with(&fl_answer(), &[("mesh", s(mesh))])), "E_DESCRIBE", "{mesh}");
    }
    assert_eq!(function_code(&with(&fl_answer(), &[("mesh", parse("1"))])), "E_DESCRIBE");
}

#[test]
fn a_listed_name_under_an_unrooted_host() {
    let a = with(&fl_answer(), &[("fn", s("source.local.invalid/fx_rate")), ("publisher", s("source.local.invalid"))]);
    for mesh in ["https://source.local.invalid", "http://127.0.0.1:8081", "http://localhost"] {
        assert_eq!(function_code(&with(&a, &[("mesh", s(mesh))])), "OK", "{mesh}");
    }
    assert_eq!(function_code(&with(&a, &[("mesh", s("https://source.example.org"))])), "E_DESCRIBE");
}

#[test]
fn last_seen_is_a_date() {
    for x in [
        r#""2026-11-30T12:00:00.000000Z""#,
        r#""2026-02-30""#,
        r#""2026-11-3""#,
        r#""30/11/2026""#,
        r#""""#,
        "20261130",
        "null",
    ] {
        assert_eq!(function_code(&with(&fl_answer(), &[("last_seen", parse(x))])), "E_DESCRIBE", "{x}");
    }
}

#[test]
fn a_listed_answer_is_checked_as_any_function_answer() {
    assert_eq!(function_code(&with(&fl_answer(), &[("publisher", s("other.example.org"))])), "E_DESCRIBE");
    let args = edit(fl_answer().get("args").unwrap(), &["quote", "type"], Some(s("date")));
    assert_eq!(function_code(&with(&fl_answer(), &[("args", args)])), "E_DESCRIBE", "against the held descriptor");
    assert_eq!(function_code(&without(&fl_answer(), &["fn_hash"])), "E_DESCRIBE");
}

#[test]
fn a_class_answer_is_never_listed() {
    let v = vector_by_id("describe/class");
    let cls = parse(str_of(&v, "input"));
    assert_eq!(describe_code(&cls, &held_of(&v), &[]), "OK");
    let listed = [
        ("listed", Value::Bool(true)),
        ("mesh", s("https://rates.example.org")),
        ("publisher", s("rates.example.org")),
        ("last_seen", s("2026-11-30")),
    ];
    for m in [&listed[0..1], &listed[1..2], &listed[3..4], &listed[..]] {
        assert_eq!(describe_code(&with(&cls, m), &held_of(&v), &[]), "E_DESCRIBE");
    }
}

// ---------------------------------------------------------------------------------------------
// 16.8: unknown members
// ---------------------------------------------------------------------------------------------

fn unknown() -> Vec<(&'static str, Value)> {
    vec![
        ("x_rank", parse("3")),
        ("score", s("0.93")),
        ("served_by", parse(r#"{"nested":[1,{"a":true}],"region":"eu"}"#)),
        ("zz", Value::Bool(false)),
    ]
}

#[test]
fn unknown_members_of_a_function_answer_are_ignored() {
    for base in [
        fl_answer(),
        without(&fl_answer(), &LISTED),
        without(&fl_answer(), &["listed", "mesh", "last_seen", "publisher"]),
    ] {
        assert_eq!(function_code(&with(&base, &unknown())), "OK", "{}", jcs(&base));
    }
}

#[test]
fn unknown_members_of_a_class_answer_are_ignored() {
    for id in ["describe/class", "describe/class-publisher", "describe/class-facets", "describe/class-functions"] {
        let v = vector_by_id(id);
        let a = with(&parse(str_of(&v, "input")), &unknown());
        let d =
            check_describe_with(&a.to_jcs(), &held_of(&v), &functions_of(&v)).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(d.kind, DescribeKind::Class, "{id}");
    }
}

#[test]
fn with_unknown_members_set_aside_the_rest_is_checked() {
    assert_eq!(function_code(&with(&with(&fl_answer(), &[("fn_hash", s("ABC"))]), &unknown())), "E_DESCRIBE");
    assert_eq!(function_code(&with(&without(&fl_answer(), &["args"]), &unknown())), "E_DESCRIBE");
    let v = vector_by_id("describe/class");
    let cls = with(&parse(str_of(&v, "input")), &[("class_hash", s(&"0".repeat(64)))]);
    assert_eq!(describe_code(&with(&cls, &unknown()), &held_of(&v), &[]), "E_DESCRIBE");
}

#[test]
fn a_member_another_kind_defines_is_still_refused() {
    let v = vector_by_id("describe/class");
    let cls = parse(str_of(&v, "input"));
    let obj = parse(str_of(&vector_by_id("describe/object"), "input"));
    let in_function = [
        ("class_hash", cls.get("class_hash").unwrap().clone()),
        ("methods", parse("{}")),
        ("descriptor", cls.get("descriptor").unwrap().clone()),
        ("call", obj.get("call").unwrap().clone()),
        ("object_id", obj.get("object_id").unwrap().clone()),
        ("short_id", obj.get("short_id").unwrap().clone()),
        ("same_as", obj.get("same_as").unwrap().clone()),
        ("domains", parse("[]")),
        ("rule", s("x")),
        ("host", s("x")),
        ("extensions", parse("{}")),
        ("resolved", parse("{}")),
        ("class", cls.get("class").unwrap().clone()),
        ("object", parse("{}")),
    ];
    for m in &in_function {
        assert_eq!(
            function_code(&with(&fl_answer(), std::slice::from_ref(m))),
            "E_DESCRIBE",
            "function answer with {}",
            m.0
        );
    }
    let in_class = [
        ("fn", s("rates.example.org/fx_rate")),
        ("fn_hash", s(&"0".repeat(64))),
        ("args", parse("{}")),
        ("returns", s("string")),
        ("call", obj.get("call").unwrap().clone()),
        ("short_id", obj.get("short_id").unwrap().clone()),
        ("domains", parse("[]")),
        ("listed", Value::Bool(true)),
        ("source", parse("{}")),
        ("tests", parse("{}")),
    ];
    for m in &in_class {
        assert_eq!(
            describe_code(&with(&cls, std::slice::from_ref(m)), &held_of(&v), &[]),
            "E_DESCRIBE",
            "class answer with {}",
            m.0
        );
    }
}

#[test]
fn object_and_catalogue_answers_keep_their_exact_members() {
    for id in ["describe/object", "describe/catalog"] {
        let v = vector_by_id(id);
        let a = parse(str_of(&v, "input"));
        assert_eq!(describe_code(&a, &held_of(&v), &[]), "OK", "{id}");
        assert_eq!(describe_code(&with(&a, &[("x_rank", parse("3"))]), &held_of(&v), &[]), "E_DESCRIBE", "{id}");
    }
}

#[test]
fn the_objects_inside_an_answer_keep_their_exact_members() {
    let v = vector_by_id("describe/class");
    let cls = parse(str_of(&v, "input"));
    let first = cls.get("methods").and_then(Value::as_object).unwrap()[0].0.clone();
    let inner = edit(&cls, &["methods", first.as_str(), "x_rank"], Some(parse("3")));
    assert_eq!(describe_code(&inner, &held_of(&v), &[]), "E_DESCRIBE");
    let fts = vector_by_id("describe/function-tests-source");
    let a = parse(str_of(&fts, "input"));
    assert_eq!(describe_code(&a, &held_of(&fts), &functions_of(&fts)), "OK");
    for m in ["tests", "source"] {
        let b = edit(&a, &[m, "x_rank"], Some(parse("3")));
        assert_eq!(describe_code(&b, &held_of(&fts), &functions_of(&fts)), "E_DESCRIBE", "{m}");
    }
}

// ---------------------------------------------------------------------------------------------
// 9.6 and 16.8: listed find results
// ---------------------------------------------------------------------------------------------

fn fr() -> Value {
    parse(str_of(&vector_by_id("describe/find-result-listed"), "input"))
}

fn find_code(r: &Value) -> String {
    match check_find_result(&r.to_jcs()) {
        Ok(_) => "OK".into(),
        Err(e) => e.code_str().into(),
    }
}

#[test]
fn a_listed_find_result_passes() {
    assert_eq!(find_code(&fr()), "OK");
    assert_eq!(find_code(&without(&fr(), &LISTED)), "OK");
    assert_eq!(find_code(&with(&fr(), &unknown())), "OK");
}

#[test]
fn a_find_results_listed_members_go_together() {
    for m in ["listed", "mesh", "publisher", "last_seen"] {
        assert_eq!(find_code(&without(&fr(), &[m])), "E_DESCRIBE", "{m}");
    }
    let held = without(&fr(), &LISTED);
    for m in ["mesh", "last_seen"] {
        let x = fr().get(m).unwrap().clone();
        assert_eq!(find_code(&with(&held, &[(m, x)])), "E_DESCRIBE", "{m} without listed");
    }
    for x in ["false", r#""true""#, "1", "null"] {
        assert_eq!(find_code(&with(&fr(), &[("listed", parse(x))])), "E_DESCRIBE", "{x}");
    }
}

#[test]
fn a_listed_find_result_names_its_fn_and_its_mesh() {
    assert_eq!(find_code(&without(&fr(), &["fn"])), "E_DESCRIBE");
    assert_eq!(find_code(&with(&fr(), &[("fn", parse("5"))])), "E_DESCRIBE");
    for mesh in [
        "https://other.example.org",
        "https://source.example.org/",
        "http://source.example.org",
        "http://127.0.0.1:8081",
    ] {
        assert_eq!(find_code(&with(&fr(), &[("mesh", s(mesh))])), "E_DESCRIBE", "{mesh}");
    }
    let unrooted = with(
        &fr(),
        &[
            ("fn", s("source.local.invalid/fx_rate")),
            ("publisher", s("source.local.invalid")),
            ("mesh", s("http://127.0.0.1:8081")),
        ],
    );
    assert_eq!(find_code(&unrooted), "OK");
    for x in [r#""2026-11-30T00:00:00.000000Z""#, r#""2026-13-01""#, "20261130"] {
        assert_eq!(find_code(&with(&fr(), &[("last_seen", parse(x))])), "E_DESCRIBE", "{x}");
    }
}

// ---------------------------------------------------------------------------------------------
// Every receipt in the new vectors verifies by section 10 (spec 14: "Every receipt in them is signed with the vector
// keys of tools/gen_vectors.py and verifies by section 10 with its host's key document alone"). Verification is
// unchanged by spec-0.7.1 (F2.6): a guard, which passes before the implementation as after it.
// ---------------------------------------------------------------------------------------------

#[test]
fn every_receipt_of_the_asof_pick_vectors_verifies() {
    let (mut seen, mut ok) = (0, 0);
    for v in vectors_of_kind("asof-pick") {
        let id = str_of(&v, "id").to_string();
        let k = keys(&v);
        for (h, text) in v.get("receipts").and_then(Value::as_object).unwrap() {
            let text = text.as_str().unwrap();
            let r = verify(text.as_bytes(), &k, None, None);
            seen += 1;
            let want = str_of(&v, "error");
            if want == "E_SIGNATURE" || want == "E_KEY_UNKNOWN" {
                // the one receipt of these vectors is the failing one: section 10's code
                assert_eq!((r.ok, r.code.map(ErrorCode::as_str)), (false, Some(want)), "{id}");
                continue;
            }
            assert!(r.ok, "{id} {h}: {:?} {}", r.code, r.detail);
            assert_eq!(r.level, Some(Level::Signed), "{id}");
            let receipt = parse(text);
            assert_eq!(r.computed_by.as_deref(), receipt.get("computed_by").and_then(Value::as_str), "{id}");
            assert_eq!(receipt.get("publisher").and_then(Value::as_str), Some(str_of(&v, "host")), "{id}");
            if id == "invalid/asof-pick-receipt-other-hash" {
                assert_ne!(r.hash.as_deref(), Some(h.as_str()), "its host serves it under another hash");
            } else {
                assert_eq!(r.hash.as_deref(), Some(h.as_str()), "{id}");
            }
            if is_valid(&v) && v.get("picked").and_then(Value::as_str) == Some(h.as_str()) {
                assert_eq!(receipt.get("withdrawn").is_some(), str_of(&v, "outcome") == "not_covered", "{id}");
            }
            ok += 1;
        }
    }
    assert_eq!((seen, ok), (18, 16));
}

#[test]
fn the_receipt_of_the_new_envelope_vectors_verifies() {
    let v = vector_by_id("envelope/job-result-reused-for-named-asof");
    let a = check_answer(200, str_of(&v, "input").as_bytes(), &keys(&v), &request_of(&v)).unwrap();
    assert_eq!(a.outcome, AnswerOutcome::Ok);
    let receipt = parse(str_of(&v, "input")).get("receipt").unwrap().clone();
    let r = verify(&receipt.to_jcs(), &keys(&v), None, None);
    assert_eq!(r.hash.as_deref(), v.get("receipt_hash").and_then(Value::as_str));
}
