//! spec-0.7.0 (draft; datumesh-spec-cr 8ca67ea) through the public API: withdrawal as the null version (R1: SPEC
//! 8.1, 5.5, 10.1), slice `members` in whatif request descriptions and the scenario echo (R3, 5.9), and test case
//! ids with `members` and `withdrawn` inputs (7.3). The vectors run in `datumesh-cli/tests/conformance.rs`; these
//! tests exercise the same rules with edited copies of the vectors' bodies. Written before the implementation:
//! they fail until the library supports the 0.7.0 rules.
//!
//! No new API is specified here (the core version is decided later, and no test pins it): everything goes through
//! `verify`, `check_answer`, `check_envelope_any`, `Request::with_whatif`, `Scenario::new` and the JSON the vectors
//! carry, so the implementer is free in how a withdrawal is represented in `Receipt`. What is assumed of the
//! existing API:
//!
//! * `verify` accepts a withdrawal receipt like any stored receipt (level `Signed`, the vector's hash);
//! * `check_answer` of a `not_covered` with a withdrawal gives `AnswerOutcome::NotCovered`, `trust` as `ok` does,
//!   `reason` the withdrawal's text, and `withdrawn` (a `Withdrawal`, not a `Receipt`) the verified withdrawal; without a receipt, `reason` alone;
//! * an edited receipt that is not re-signed fails with its schema or string code if it breaks a rule of steps 1 to
//!   4 (those run before the signature), and with `E_SIGNATURE` when it passes them: a reason of exactly 1024 bytes
//!   is such a case. No test here needs a signature of its own: the `sign` feature has no builder for a withdrawal.

mod common;

use common::*;
use datumesh_core::json::{self, Value};
use datumesh_core::{
    check_answer, sha256_hex, verify, AnswerOutcome, Cell, Level, Request, Scalar, Scenario, TrustLabel,
};

fn status(v: &Value) -> u16 {
    v.get("status").and_then(Value::as_number_text).unwrap().parse().unwrap()
}

fn input(v: &Value) -> Value {
    json::parse(str_of(v, "input").as_bytes()).unwrap()
}

fn plain_request(v: &Value) -> Request {
    let r = v.get("request").unwrap();
    Request::new(str_of(r, "cell_id"), r.get("asof").and_then(Value::as_str)).unwrap()
}

fn code_of(r: &datumesh_core::VerifyResult) -> &'static str {
    r.code.map(|c| c.as_str()).unwrap_or("OK")
}

/// `check_answer` of `body` against the vector's request (with `asof` replaced when given): the code, or "OK".
fn answer_code(v: &Value, body: &Value) -> &'static str {
    match check_answer(status(v), &body.to_jcs(), &keys(v), &plain_request(v)) {
        Ok(_) => "OK",
        Err(e) => e.code_str(),
    }
}

/// A path step: an object member or an array index.
#[derive(Clone, Copy)]
enum Seg<'a> {
    K(&'a str),
    I(usize),
}

/// `v` with the value at `path` replaced (or an object member removed when `new` is None).
fn set(v: &Value, path: &[Seg], new: Option<Value>) -> Value {
    match (path.split_first(), v) {
        (None, _) => new.expect("a value to put in place"),
        (Some((Seg::K(k), rest)), Value::Object(m)) => {
            let mut out = Vec::new();
            let mut seen = false;
            for (name, x) in m {
                if name == k {
                    seen = true;
                    if rest.is_empty() && new.is_none() {
                        continue;
                    }
                    out.push((name.clone(), set(x, rest, new.clone())));
                } else {
                    out.push((name.clone(), x.clone()));
                }
            }
            if !seen {
                out.push((k.to_string(), new.expect("a value to add")));
            }
            Value::Object(out)
        }
        (Some((Seg::I(i), rest)), Value::Array(a)) => {
            let mut out = a.clone();
            if rest.is_empty() && new.is_none() {
                out.remove(*i);
            } else {
                out[*i] = set(&a[*i], rest, new);
            }
            Value::Array(out)
        }
        _ => panic!("set: no such path"),
    }
}

/// The path of the first override of the echoed scenario, then `tail`.
fn first_override_path<'a>(tail: &[Seg<'a>]) -> Vec<Seg<'a>> {
    let mut path = vec![Seg::K("scenario"), Seg::K("overrides"), Seg::I(0)];
    path.extend_from_slice(tail);
    path
}

fn s(text: &str) -> Value {
    Value::String(text.to_string())
}

// ---------------------------------------------------------------------------------------------
// R1: a withdrawal receipt
// ---------------------------------------------------------------------------------------------

const WITHDRAWN: [&str; 4] = [
    "receipt/withdrawn-primary",
    "receipt/withdrawn-relayed",
    "receipt/withdrawn-max-length",
    "receipt/withdrawn-non-ascii",
];

fn withdrawal() -> Value {
    vector_by_id("receipt/withdrawn-primary")
}

fn verify_value(vec: &Value, receipt: &Value) -> datumesh_core::VerifyResult {
    verify(&receipt.to_jcs(), &keys(vec), None, None)
}

#[test]
fn signed_withdrawals_verify_at_level_signed() {
    for id in WITHDRAWN {
        let v = vector_by_id(id);
        let r = verify(str_of(&v, "input").as_bytes(), &keys(&v), None, None);
        assert!(r.ok, "{id}: {}", r.detail);
        assert_eq!(r.level, Some(Level::Signed), "{id}");
        assert_eq!(r.hash.as_deref(), Some(str_of(&v, "sha256")), "{id}");
    }
}

#[test]
fn the_receipt_payload_and_hash_are_the_canonical_form_with_withdrawn() {
    for id in WITHDRAWN {
        let v = vector_by_id(id);
        let payload = datumesh_core::receipt_payload(str_of(&v, "input").as_bytes()).unwrap();
        assert_eq!(String::from_utf8(payload).unwrap(), str_of(&v, "canonical"), "{id}");
        assert_eq!(datumesh_core::receipt_hash(str_of(&v, "input").as_bytes()).unwrap(), str_of(&v, "sha256"), "{id}");
        // `withdrawn` is a member of the signed payload, sorted among the others: after `valid`'s successors
        assert!(
            str_of(&v, "canonical").ends_with(&format!(
                "\"withdrawn\":{}}}",
                jcs(&s(str_of(&json::parse(str_of(&v, "input").as_bytes()).unwrap(), "withdrawn")))
            )),
            "{id}"
        );
    }
}

#[test]
fn a_reason_that_passes_steps_1_to_4_reaches_the_signature() {
    // Not re-signed: a well-formed reason of another text is E_SIGNATURE, which proves steps 1 to 4 accepted it.
    let v = withdrawal();
    let r = input(&v);
    for (reason, why) in [
        ("Another reason, same signature.".to_string(), "plain"),
        ("a".repeat(1024), "1024 bytes, the summary limit"),
        ("\u{e9}".repeat(512), "1024 bytes of two-byte characters"),
        ("Zur\u{fc}ckgezogen: \u{20ac}1.10".to_string(), "non-ASCII NFC"),
    ] {
        let got = verify_value(&v, &set(&r, &[Seg::K("withdrawn")], Some(s(&reason))));
        assert_eq!(code_of(&got), "E_SIGNATURE", "{why}");
    }
}

#[test]
fn the_reason_follows_the_string_rules_and_the_summary_limit() {
    let v = withdrawal();
    let r = input(&v);
    for (reason, code) in [
        ("a".repeat(1025), "E_CANON_LIMIT"),
        ("\u{e9}".repeat(513), "E_CANON_LIMIT"),
        ("a\nb".to_string(), "E_CANON_STRING"),
        ("a\u{0}b".to_string(), "E_CANON_STRING"),
        ("e\u{301}".to_string(), "E_CANON_STRING"),
        (String::new(), "E_SCHEMA"),
    ] {
        let got = verify_value(&v, &set(&r, &[Seg::K("withdrawn")], Some(s(&reason))));
        assert_eq!(code_of(&got), code, "{reason:?}");
    }
    for bad in ["null", "1", "true", "[\"x\"]", "{\"a\":\"b\"}"] {
        let got = verify_value(&v, &set(&r, &[Seg::K("withdrawn")], Some(parse(bad))));
        assert_eq!(code_of(&got), "E_SCHEMA", "{bad}");
    }
}

#[test]
fn withdrawn_and_a_value_exclude_each_other_and_one_is_required() {
    let v = withdrawal();
    let r = input(&v);
    assert!(verify_value(&v, &r).ok, "the withdrawal itself verifies");
    let with = |members: &[(&str, &str)]| {
        let mut out = r.clone();
        for (k, x) in members {
            out = set(&out, &[Seg::K(k)], Some(s(x)));
        }
        verify_value(&v, &out)
    };
    assert_eq!(code_of(&with(&[("type", "number"), ("value", "1.1")])), "E_SCHEMA");
    assert_eq!(code_of(&with(&[("type", "number")])), "E_SCHEMA");
    assert_eq!(code_of(&with(&[("value", "1.1")])), "E_SCHEMA");
    assert_eq!(code_of(&verify_value(&v, &set(&r, &[Seg::K("withdrawn")], None))), "E_SCHEMA");
}

#[test]
fn only_a_stored_cell_is_withdrawn_so_inputs_is_empty() {
    let v = withdrawal();
    assert!(verify_value(&v, &input(&v)).ok, "the withdrawal itself verifies");
    let got = verify_value(&v, &set(&input(&v), &[Seg::K("inputs")], Some(Value::Array(vec![s(&"a".repeat(64))]))));
    assert_eq!(code_of(&got), "E_SCHEMA");
}

#[test]
fn stored_receipt_checks_still_apply_to_a_withdrawal() {
    let v = withdrawal();
    let r = input(&v);
    // These break a check before the signature: publisher against cell.ns (step 5 of 10.1), tx <= asof <= issued
    // (8.2), and the valid echo of the cell's date.
    let got = verify_value(&v, &set(&r, &[Seg::K("publisher")], Some(s("other.example.org"))));
    assert_eq!(code_of(&got), "E_PUBLISHER_MISMATCH");
    let got = verify_value(&v, &set(&r, &[Seg::K("tx")], Some(s("2024-03-17T00:00:00.000000Z"))));
    assert_eq!(code_of(&got), "E_TIME_ORDER");
    let got = verify_value(&v, &set(&r, &[Seg::K("valid"), Seg::K("date"), Seg::K("value")], Some(s("2024-03-14"))));
    assert_eq!(code_of(&got), "E_VALID_MISMATCH");
}

// ---------------------------------------------------------------------------------------------
// R1: not_covered with a withdrawal (5.5), and its binding at step 5
// ---------------------------------------------------------------------------------------------

fn nc() -> Value {
    vector_by_id("envelope/not-covered-withdrawn")
}

#[test]
fn not_covered_with_a_withdrawal() {
    let v = nc();
    let a = check_answer(status(&v), str_of(&v, "input").as_bytes(), &keys(&v), &plain_request(&v)).unwrap();
    assert_eq!(a.outcome, AnswerOutcome::NotCovered);
    assert_eq!(a.trust, Some(TrustLabel::Primary));
    assert_eq!(a.reason.as_deref(), input(&v).get("reason").and_then(Value::as_str));
    // The withdrawal is not a valued `Receipt`: `Answer::withdrawn` (a `Withdrawal`) holds it.
    assert!(a.withdrawn.is_some(), "the withdrawal, verified");
    assert!(a.receipt.is_none());
    assert!(a.fault.is_none() && a.error.is_none());
}

#[test]
fn a_relayed_withdrawal_is_trust_relayed() {
    let v = vector_by_id("envelope/not-covered-withdrawn-relayed");
    let a = check_answer(status(&v), str_of(&v, "input").as_bytes(), &keys(&v), &plain_request(&v)).unwrap();
    assert_eq!((a.outcome, a.trust), (AnswerOutcome::NotCovered, Some(TrustLabel::Relayed)));
}

#[test]
fn receipt_trust_and_reason_go_together() {
    let v = nc();
    let body = input(&v);
    assert_eq!(answer_code(&v, &body), "OK");
    assert_eq!(answer_code(&v, &set(&body, &[Seg::K("trust")], None)), "E_ENVELOPE");
    assert_eq!(answer_code(&v, &set(&body, &[Seg::K("reason")], None)), "E_ENVELOPE");
    let reason = body.get("reason").and_then(Value::as_str).unwrap().to_string();
    for bad in [s(""), s(&format!("{reason} ")), parse("1")] {
        assert_eq!(answer_code(&v, &set(&body, &[Seg::K("reason")], Some(bad.clone()))), "E_ENVELOPE", "{bad:?}");
    }
    for trust in ["computed", "relayed", "bogus"] {
        assert_eq!(answer_code(&v, &set(&body, &[Seg::K("trust")], Some(s(trust)))), "E_ENVELOPE", "{trust}");
    }
}

#[test]
fn a_withdrawal_is_not_a_fault_or_an_error() {
    let v = nc();
    let body = input(&v);
    assert_eq!(answer_code(&v, &body), "OK");
    assert_eq!(answer_code(&v, &set(&body, &[Seg::K("fault")], Some(s("E_FORMULA_ABSENT")))), "E_ENVELOPE");
    assert_eq!(answer_code(&v, &set(&body, &[Seg::K("error")], Some(s("E_NAME_UNBOUND")))), "E_ENVELOPE");
}

#[test]
fn a_withdrawal_is_never_ok_or_stale_and_a_value_receipt_is_never_not_covered() {
    let v = nc();
    let body = input(&v);
    let no_reason = set(&body, &[Seg::K("reason")], None);
    let as_ok = set(&no_reason, &[Seg::K("outcome")], Some(s("ok")));
    let as_stale =
        set(&set(&no_reason, &[Seg::K("outcome")], Some(s("stale"))), &[Seg::K("age_seconds")], Some(parse("1")));
    for (b, label) in [(as_ok, "ok"), (as_stale, "stale")] {
        let got = check_answer(200, &b.to_jcs(), &keys(&v), &plain_request(&v));
        assert_eq!(got.unwrap_err().code_str(), "E_ENVELOPE", "{label}");
    }
    let ok = vector_by_id("envelope/ok-primary");
    let b = set(&set(&input(&ok), &[Seg::K("outcome")], Some(s("not_covered"))), &[Seg::K("reason")], Some(s("x")));
    assert_eq!(check_answer(404, &b.to_jcs(), &keys(&ok), &plain_request(&ok)).unwrap_err().code_str(), "E_ENVELOPE");
}

#[test]
fn the_status_of_a_not_covered_with_a_withdrawal_is_404() {
    let v = nc();
    assert!(check_answer(404, str_of(&v, "input").as_bytes(), &keys(&v), &plain_request(&v)).is_ok());
    for st in [200u16, 202, 400, 403, 500] {
        let got = check_answer(st, str_of(&v, "input").as_bytes(), &keys(&v), &plain_request(&v));
        assert_eq!(got.unwrap_err().code_str(), "E_ENVELOPE", "{st}");
    }
}

#[test]
fn step_4_the_withdrawals_signature_is_verified() {
    let v = nc();
    let text = "Altered after signing.";
    let b = set(
        &set(&input(&v), &[Seg::K("receipt"), Seg::K("withdrawn")], Some(s(text))),
        &[Seg::K("reason")],
        Some(s(text)),
    );
    assert_eq!(answer_code(&v, &b), "E_SIGNATURE");
}

#[test]
fn step_5_the_cell_the_asof_and_the_pin() {
    let v = nc();
    let body = str_of(&v, "input").as_bytes().to_vec();
    let cell_id = str_of(v.get("request").unwrap(), "cell_id").to_string();
    let k = keys(&v);
    let at = |asof: Option<&str>| check_answer(404, &body, &k, &Request::new(&cell_id, asof).unwrap());
    // the withdrawal stands from its asof on: a later request asof is covered, an earlier one is not
    assert!(at(Some("2024-03-18T09:00:00.000000Z")).is_ok());
    assert!(at(Some("2024-03-16T09:00:00.000000Z")).is_ok());
    assert_eq!(at(Some("2024-03-16T08:59:59.999999Z")).unwrap_err().code_str(), "E_ENVELOPE");
    assert!(at(None).is_ok(), "no asof sent: nothing to compare");
    assert_eq!(
        check_answer(404, &body, &k, &Request::new(&"0".repeat(64), None).unwrap()).unwrap_err().code_str(),
        "E_ENVELOPE"
    );
    let fn_hash = input(&v)
        .get("receipt")
        .unwrap()
        .get("cell")
        .unwrap()
        .get("fn_hash")
        .and_then(Value::as_str)
        .unwrap()
        .to_string();
    // a pinned answer echoes fn_hash (5.5 step 3a): the vector's body has none, so it is added here
    let pinned_body = set(&input(&v), &[Seg::K("fn_hash")], Some(s(&fn_hash))).to_jcs();
    let pinned =
        |h: &str| check_answer(404, &pinned_body, &k, &Request::new(&cell_id, None).unwrap().with_pin(h).unwrap());
    assert!(pinned(&fn_hash).is_ok());
    assert_eq!(pinned(&"1".repeat(64)).unwrap_err().code_str(), "E_ENVELOPE");
    // step 6: a fn_hash in the body equals the receipt's
    let with_fn = |h: &str| answer_code(&v, &set(&input(&v), &[Seg::K("fn_hash")], Some(s(h))));
    assert_eq!(with_fn(&fn_hash), "OK");
    assert_eq!(with_fn(&"1".repeat(64)), "E_ENVELOPE");
}

#[test]
fn a_primary_withdrawal_is_never_computed_whatever_host_was_asked() {
    let v = nc();
    let req = plain_request(&v).with_mesh("rates.example.org").unwrap();
    assert!(check_answer(404, str_of(&v, "input").as_bytes(), &keys(&v), &req).is_ok(), "primary is fine");
    let b = set(&input(&v), &[Seg::K("trust")], Some(s("computed")));
    assert_eq!(check_answer(404, &b.to_jcs(), &keys(&v), &req).unwrap_err().code_str(), "E_ENVELOPE");
}

#[test]
fn reason_without_a_receipt_is_a_labels_answer() {
    let v = vector_by_id("envelope/not-covered-reason-label");
    let body = input(&v);
    assert_eq!(body.as_object().unwrap().len(), 2, "outcome and reason only");
    let a = check_answer(status(&v), str_of(&v, "input").as_bytes(), &keys(&v), &plain_request(&v)).unwrap();
    assert_eq!(a.outcome, AnswerOutcome::NotCovered);
    assert!(a.receipt.is_none() && a.trust.is_none() && a.fault.is_none() && a.error.is_none());
    assert_eq!(a.reason.as_deref(), body.get("reason").and_then(Value::as_str));
    for (k, bad) in [
        ("reason", s("")),
        ("reason", parse("5")),
        ("reason", s(&"x".repeat(1025))),
        ("trust", s("primary")),
        ("fault", s("E_FORMULA_ABSENT")),
        ("error", s("E_NAME_UNBOUND")),
    ] {
        assert_eq!(answer_code(&v, &set(&body, &[Seg::K(k)], Some(bad.clone()))), "E_ENVELOPE", "{k}: {bad:?}");
    }
}

#[test]
fn reason_on_another_outcome_is_refused() {
    let ok = vector_by_id("envelope/ok-primary");
    assert!(check_answer(200, str_of(&ok, "input").as_bytes(), &keys(&ok), &plain_request(&ok)).is_ok());
    let b = set(&input(&ok), &[Seg::K("reason")], Some(s("x")));
    assert_eq!(check_answer(200, &b.to_jcs(), &keys(&ok), &plain_request(&ok)).unwrap_err().code_str(), "E_ENVELOPE");
}

// ---------------------------------------------------------------------------------------------
// R3: slice members in whatif request descriptions and the scenario echo (5.9)
// ---------------------------------------------------------------------------------------------

fn ms() -> Value {
    vector_by_id("envelope/scenario-slice-members")
}

fn whatif_request(v: &Value) -> Request {
    let r = v.get("request").unwrap();
    Request::new(str_of(r, "cell_id"), r.get("asof").and_then(Value::as_str))
        .unwrap()
        .with_whatif(r.get("overrides").unwrap(), r.get("solve").and_then(Value::as_str))
        .unwrap()
}

fn request_with(v: &Value, overrides: Value) -> Result<Request, datumesh_core::InvalidRequest> {
    let r = v.get("request").unwrap();
    Request::new(str_of(r, "cell_id"), r.get("asof").and_then(Value::as_str)).unwrap().with_whatif(&overrides, None)
}

fn scen_code(v: &Value, body: &Value) -> &'static str {
    match check_answer(200, &body.to_jcs(), &keys(v), &whatif_request(v)) {
        Ok(_) => "OK",
        Err(e) => e.code_str(),
    }
}

fn overrides_of(v: &Value) -> Vec<Value> {
    match v.get("request").unwrap().get("overrides").unwrap() {
        Value::Array(a) => a.clone(),
        _ => panic!(),
    }
}

#[test]
fn a_members_override_scenario_is_echoed_with_members_sorted_by_cell_id() {
    let v = ms();
    let a = check_answer(200, str_of(&v, "input").as_bytes(), &keys(&v), &whatif_request(&v)).unwrap();
    assert_eq!(a.outcome, AnswerOutcome::Scenario);
    assert!(a.receipt.is_none() && a.trust.is_none());
    let sc = a.scenario.as_ref().unwrap();
    let echoed = input(&v).get("scenario").unwrap().get("overrides").unwrap().clone();
    assert_eq!(jcs(sc.overrides()), jcs(&echoed));
    assert_eq!(
        jcs(&echoed),
        jcs(v.get("request").unwrap().get("overrides").unwrap()),
        "the echo is the request's, canonical"
    );
    let Value::Array(items) = sc.overrides() else { panic!() };
    let Value::Object(first) = &items[0] else { panic!() };
    let mut names: Vec<&str> = first.iter().map(|(k, _)| k.as_str()).collect();
    names.sort();
    assert_eq!(names, ["members", "slice"]);
    let Some(Value::Array(members)) = items[0].get("members") else { panic!() };
    let ids: Vec<String> =
        members.iter().map(|m| Cell::from_value(m.get("cell").unwrap()).unwrap().id().to_string()).collect();
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted);
}

#[test]
fn scenario_new_takes_a_members_override() {
    let v = ms();
    let sc = input(&v).get("scenario").unwrap().clone();
    let cell = Cell::from_value(sc.get("cell").unwrap()).unwrap();
    let value =
        Scalar::from_json(&parse(&format!("{{\"type\":\"number\",\"value\":\"{}\"}}", str_of(&sc, "value"))).to_jcs())
            .unwrap();
    let made = Scenario::new(cell, value, str_of(&sc, "asof"), sc.get("overrides").unwrap());
    assert!(made.is_ok(), "{:?}", made.err());
}

#[test]
fn an_empty_members_is_valid_and_present() {
    let v = vector_by_id("envelope/scenario-slice-members-empty");
    assert_eq!(scen_code(&v, &input(&v)), "OK");
    let o = overrides_of(&v);
    assert_eq!(o[0].get("members"), Some(&Value::Array(vec![])));
    let no_members = set(&o[0], &[Seg::K("members")], None);
    assert!(request_with(&v, Value::Array(vec![no_members])).is_err(), "members is present even when empty");
}

#[test]
fn the_echo_must_equal_the_requests_members_byte_for_byte() {
    let v = ms();
    let body = input(&v);
    let p = first_override_path;
    assert_eq!(scen_code(&v, &body), "OK");
    assert_eq!(
        scen_code(
            &v,
            &set(&body, &p(&[Seg::K("members"), Seg::I(0), Seg::K("value"), Seg::K("value")]), Some(s("9.9")))
        ),
        "E_ENVELOPE"
    );
    assert_eq!(scen_code(&v, &set(&body, &p(&[Seg::K("members"), Seg::I(1)]), None)), "E_ENVELOPE");
    let o = &body.get("scenario").unwrap().get("overrides").unwrap();
    let Value::Array(os) = o else { panic!() };
    let Some(Value::Array(members)) = os[0].get("members") else { panic!() };
    let reversed: Vec<Value> = members.iter().rev().cloned().collect();
    assert_eq!(scen_code(&v, &set(&body, &p(&[Seg::K("members")]), Some(Value::Array(reversed)))), "E_ENVELOPE");
    let mut doubled = members.clone();
    doubled.push(members[0].clone());
    assert_eq!(scen_code(&v, &set(&body, &p(&[Seg::K("members")]), Some(Value::Array(doubled)))), "E_ENVELOPE");
    assert_eq!(scen_code(&v, &set(&body, &p(&[Seg::K("members")]), Some(Value::Array(vec![])))), "E_ENVELOPE");
    for bad in ["null", "{}", "\"x\"", "1", "[null]", "[{}]", "[{\"cell\":1,\"value\":1}]"] {
        assert_eq!(scen_code(&v, &set(&body, &p(&[Seg::K("members")]), Some(parse(bad)))), "E_ENVELOPE", "{bad}");
    }
    assert_eq!(
        scen_code(&v, &set(&body, &p(&[Seg::K("members"), Seg::I(0), Seg::K("extra")]), Some(parse("1")))),
        "E_ENVELOPE"
    );
    assert_eq!(
        scen_code(
            &v,
            &set(&body, &p(&[Seg::K("members"), Seg::I(0), Seg::K("value"), Seg::K("type")]), Some(s("string")))
        ),
        "E_ENVELOPE"
    );
}

#[test]
fn the_echo_of_a_members_request_is_never_the_add_and_remove_form_or_both() {
    let v = ms();
    let body = input(&v);
    let o0 = overrides_of(&v).remove(0);
    let slice = o0.get("slice").unwrap().clone();
    let path = |tail: Seg<'static>| first_override_path(&[tail]);
    let add_form = parse(&format!("{{\"slice\":{},\"add\":[],\"remove\":[]}}", jcs(&slice)));
    assert_eq!(scen_code(&v, &set(&body, &path(Seg::K("members"))[..3], Some(add_form))), "E_ENVELOPE");
    assert_eq!(scen_code(&v, &set(&body, &path(Seg::K("add")), Some(parse("[]")))), "E_ENVELOPE");
    assert_eq!(scen_code(&v, &set(&body, &path(Seg::K("remove")), Some(parse("[]")))), "E_ENVELOPE");
}

#[test]
fn two_members_overrides_are_sorted_by_slice_id() {
    let v = vector_by_id("envelope/scenario-slice-members-two-slices");
    let body = input(&v);
    assert_eq!(scen_code(&v, &body), "OK");
    let Some(Value::Array(os)) = body.get("scenario").unwrap().get("overrides").cloned() else { panic!() };
    assert_eq!(os.len(), 2);
    let swapped =
        set(&body, &[Seg::K("scenario"), Seg::K("overrides")], Some(Value::Array(os.iter().rev().cloned().collect())));
    assert_eq!(scen_code(&v, &swapped), "E_ENVELOPE");
    let reqs = overrides_of(&v);
    assert!(
        request_with(&v, Value::Array(reqs.iter().rev().cloned().collect())).is_err(),
        "the request's overrides are sorted by id"
    );
}

#[test]
fn malformed_members_request_descriptions_are_the_callers_error() {
    let v = ms();
    let o = overrides_of(&v).remove(0);
    assert!(request_with(&v, Value::Array(vec![o.clone()])).is_ok(), "the well-formed description is accepted");
    let Some(Value::Array(members)) = o.get("members").cloned() else { panic!() };
    let m0 = members[0].clone();
    let with = |k: &str, x: Value| set(&o, &[Seg::K(k)], Some(x));
    let bad: Vec<(&str, Value)> = vec![
        ("with add", with("add", parse("[]"))),
        ("with remove", with("remove", parse("[]"))),
        ("members an object", with("members", parse("{}"))),
        ("members null", with("members", Value::Null)),
        ("a cell twice", with("members", Value::Array(vec![m0.clone(), m0.clone()]))),
        ("unsorted", with("members", Value::Array(members.iter().rev().cloned().collect()))),
        ("no value", with("members", Value::Array(vec![set(&m0, &[Seg::K("value")], None)]))),
        (
            "a bad value",
            with("members", Value::Array(vec![set(&m0, &[Seg::K("value"), Seg::K("value")], Some(s("01")))])),
        ),
        ("an extra member", with("members", Value::Array(vec![set(&m0, &[Seg::K("extra")], Some(parse("1")))]))),
        ("no slice", set(&o, &[Seg::K("slice")], None)),
        ("a cell is not a slice", with("slice", m0.get("cell").unwrap().clone())),
    ];
    for (why, o) in bad {
        assert!(request_with(&v, Value::Array(vec![o])).is_err(), "{why}");
    }
    // a slice may not be overridden twice, by members or by add and remove
    assert!(request_with(&v, Value::Array(vec![o.clone(), o.clone()])).is_err());
    let slice = o.get("slice").unwrap().clone();
    let add_form = parse(&format!("{{\"slice\":{},\"add\":[],\"remove\":[]}}", jcs(&slice)));
    assert!(request_with(&v, Value::Array(vec![o, add_form])).is_err());
}

#[test]
fn the_one_member_and_with_value_vectors() {
    for id in ["envelope/scenario-slice-members-one", "envelope/scenario-slice-members-with-value"] {
        let v = vector_by_id(id);
        let a = check_answer(status(&v), str_of(&v, "input").as_bytes(), &keys(&v), &whatif_request(&v))
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(a.outcome, AnswerOutcome::Scenario, "{id}");
        let echoed = input(&v).get("scenario").unwrap().get("overrides").unwrap().clone();
        assert_eq!(jcs(a.scenario.as_ref().unwrap().overrides()), jcs(&echoed), "{id}");
    }
}

#[test]
fn the_bad_request_answers_for_members_are_e_slice_member() {
    for id in [
        "envelope/whatif-bad-request-members-with-add",
        "envelope/whatif-bad-request-members-with-remove",
        "envelope/whatif-bad-request-members-not-member",
    ] {
        let v = vector_by_id(id);
        let a = check_answer(status(&v), str_of(&v, "input").as_bytes(), &keys(&v), &plain_request(&v))
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(a.outcome, AnswerOutcome::BadRequest, "{id}");
        assert_eq!(a.error.map(|e| e.as_str()), Some("E_SLICE_MEMBER"), "{id}");
    }
}

#[test]
fn a_scenario_with_members_needs_overrides_in_the_request() {
    let v = ms();
    assert_eq!(scen_code(&v, &input(&v)), "OK");
    let got = check_answer(200, str_of(&v, "input").as_bytes(), &keys(&v), &plain_request(&v));
    assert_eq!(got.unwrap_err().code_str(), "E_ENVELOPE");
}

// ---------------------------------------------------------------------------------------------
// 7.3: test case ids with members and withdrawn inputs
// ---------------------------------------------------------------------------------------------

fn case_id(test: &Value) -> String {
    sha256_hex(&test.to_jcs())[..16].to_string()
}

#[test]
fn the_case_id_is_the_first_16_hex_digits_of_the_sha256_of_the_tests_jcs() {
    for name in ["members", "members-empty", "members-one", "withdrawn", "withdrawn-in-members"] {
        let v = vector_by_id(&format!("jcs/test-case-id-inputs-{name}"));
        let test = json::parse(str_of(&v, "input").as_bytes()).unwrap();
        assert_eq!(case_id(&test), str_of(&v, "sha256")[..16], "{name}");
        assert!(str_of(&v, "description").contains(&case_id(&test)), "{name}");
        // the library's own JCS agrees
        let out = datumesh_cli_free_jcs(str_of(&v, "input"));
        assert_eq!(sha256_hex(out.as_bytes()), str_of(&v, "sha256"), "{name}");
    }
}

fn datumesh_cli_free_jcs(text: &str) -> String {
    jcs(&json::parse(text.as_bytes()).unwrap())
}

#[test]
fn two_tests_with_different_members_are_two_cases() {
    let a = json::parse(str_of(&vector_by_id("jcs/test-case-id-inputs-members"), "input").as_bytes()).unwrap();
    let Some((k, Value::Object(slice_inputs))) = a.get("inputs").and_then(Value::as_object).map(|o| o[0].clone())
    else {
        panic!()
    };
    let Some(Value::Object(members)) = slice_inputs.iter().find(|(n, _)| n == "members").map(|(_, x)| x.clone()) else {
        panic!()
    };
    // the same members in another order: the same case (JCS sorts them)
    let reversed = Value::Object(members.iter().rev().cloned().collect());
    let b = set(&a, &[Seg::K("inputs"), Seg::K(&k), Seg::K("members")], Some(reversed));
    assert_eq!(case_id(&a), case_id(&b));
    // another value for a member, or no members: other cases
    let first = members[0].0.clone();
    let changed =
        set(&a, &[Seg::K("inputs"), Seg::K(&k), Seg::K("members"), Seg::K(&first), Seg::K("value")], Some(s("1.15")));
    assert_ne!(case_id(&a), case_id(&changed));
    let empty = set(&a, &[Seg::K("inputs"), Seg::K(&k), Seg::K("members")], Some(parse("{}")));
    assert_ne!(case_id(&a), case_id(&empty));
}

#[test]
fn a_withdrawal_verifies_at_level_signed_with_a_resolver_too() {
    // A withdrawal is a stored version with no inputs: step 7 (recomputation) is for computed receipts, so the level
    // stays `signed`, never `recomputed`, whatever the resolver offers (coordinator decision, R1).
    use datumesh_core::{MapResolver, Resolver};
    for id in WITHDRAWN {
        let v = vector_by_id(id);
        let bytes = str_of(&v, "input").as_bytes();
        let empty = MapResolver::new();
        let r = verify(bytes, &keys(&v), Some(&empty as &dyn Resolver), None);
        assert!(r.ok, "{id}: {r:?}");
        assert_eq!(r.level, Some(Level::Signed), "{id}");
        assert_eq!(r.hash.as_deref(), Some(str_of(&v, "sha256")), "{id}");
        // with a value offered for the withdrawn cell, as the vectors' `recompute` does for a computed one
        let cell = Cell::from_value(input(&v).get("cell").unwrap()).unwrap();
        let mut offered = MapResolver::new();
        offered.insert_value(cell.id(), Scalar::from_json(br#"{"type":"number","value":"1.1"}"#).unwrap());
        offered.insert_lineage(cell.id(), Vec::<String>::new());
        let r = verify(bytes, &keys(&v), Some(&offered as &dyn Resolver), None);
        assert!(r.ok, "{id}: {r:?}");
        assert_eq!(r.level, Some(Level::Signed), "{id}");
    }
}
