//! Feature `sign`: publishers sign withdrawals (R1, SPEC 8.1, 10.1; spec-0.7.0 draft). Written before the
//! implementation: it does not compile until the builder API below exists.
//!
//! API assumed (additions to `ReceiptBuilder`, nothing existing changes):
//!
//! * `ReceiptBuilder::withdrawn(self, reason: &str) -> Self`: the cell has no value from its `asof` on; `reason` is
//!   the `withdrawn` member. It replaces `value` (type and value): a builder given both is refused by
//!   `sign_withdrawal`. It keeps `cell`, `valid`, `asof`, `tx`, `issued`, `publisher`, `signer_host`, `licence`,
//!   `summary` and `source`.
//! * `ReceiptBuilder::sign_withdrawal(&self, key: &SigningKey) -> Result<Withdrawal>`: checks the members as
//!   `Withdrawal::from_json` does (steps 2 to 4 of 10.1), then signs the payload (8.3) with `key`;
//!   `computed_by` is `<signer host>#<key id>`. Errors: `E_SCHEMA` for a member not set, a value also set, or
//!   `inputs` that are not empty; `E_CANON_STRING` or `E_CANON_LIMIT` for a reason the summary rules refuse (3.5);
//!   `E_SCHEMA` for an empty reason.
//! * `ReceiptBuilder::sign` (valued receipts) refuses a builder that has `withdrawn` (`E_SCHEMA`).
#![cfg(feature = "sign")]

mod common;

use common::*;
use datumesh_core::json::{self, Value};
use datumesh_core::{
    check_answer, verify, AnswerOutcome, Level, ReceiptBuilder, Request, SigningKey, TrustLabel, Withdrawal,
};

fn seed(v: &Value) -> [u8; 32] {
    hex(str_of(v.get("keypair").unwrap(), "seed")).try_into().unwrap()
}

/// A builder holding every member of `w` except `sig` and `computed_by`.
fn builder_from(w: &Withdrawal) -> ReceiptBuilder {
    let b = ReceiptBuilder::new()
        .cell(w.cell().clone())
        .valid(w.valid().clone())
        .asof(w.asof())
        .tx(w.tx())
        .issued(w.issued())
        .publisher(w.publisher())
        .signer_host(w.signer_host())
        .licence(w.licence())
        .summary(w.summary())
        .withdrawn(w.withdrawn());
    match w.source() {
        Some(source) => b.source(source.clone()),
        None => b,
    }
}

fn primary() -> (Value, Withdrawal, SigningKey) {
    let v = vector_by_id("receipt/withdrawn-primary");
    let parsed = Withdrawal::from_json(str_of(&v, "input").as_bytes()).unwrap();
    let key = SigningKey::from_seed(&seed(&v));
    (v, parsed, key)
}

#[test]
fn reproduces_the_vector_byte_for_byte() {
    let (v, parsed, key) = primary();
    let w = builder_from(&parsed).sign_withdrawal(&key).unwrap();
    assert_eq!(w.payload(), str_of(&v, "canonical").as_bytes());
    assert_eq!(w.sig(), str_of(&v, "sig"));
    assert_eq!(w.hash(), str_of(&v, "sha256"));
    assert_eq!(w.computed_by(), "rates.example.org#d712b32a2cc5cb7c");
    assert_eq!(w, parsed);
}

#[test]
fn every_signed_withdrawal_vector_round_trips() {
    for id in [
        "receipt/withdrawn-primary",
        "receipt/withdrawn-relayed",
        "receipt/withdrawn-max-length",
        "receipt/withdrawn-non-ascii",
    ] {
        let v = vector_by_id(id);
        let parsed = Withdrawal::from_json(str_of(&v, "input").as_bytes()).unwrap();
        let key = SigningKey::from_seed(&seed(&v));
        let w = builder_from(&parsed).sign_withdrawal(&key).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!((w.payload(), w.sig(), w.hash()), (parsed.payload(), parsed.sig(), parsed.hash()), "{id}");
        assert_eq!(w.hash(), str_of(&v, "sha256"), "{id}");
        assert_eq!(w, parsed, "{id}");
    }
}

#[test]
fn the_result_verifies_at_level_signed_and_round_trips_through_from_json() {
    let (v, parsed, key) = primary();
    let w = builder_from(&parsed).withdrawn("Withdrawn again, for another reason.").sign_withdrawal(&key).unwrap();
    assert_ne!(w.hash(), parsed.hash());
    let r = verify(w.canonical(), &keys(&v), None, None);
    assert!(r.ok, "{r:?}");
    assert_eq!(r.level, Some(Level::Signed));
    assert_eq!(r.hash.as_deref(), Some(w.hash()));
    let back = Withdrawal::from_json(w.canonical()).unwrap();
    assert_eq!(back, w);
    assert_eq!((back.canonical(), back.hash()), (w.canonical(), w.hash()));
    assert_eq!(back.withdrawn(), "Withdrawn again, for another reason.");
}

#[test]
fn a_relayed_withdrawal_is_trust_relayed() {
    let v = vector_by_id("receipt/withdrawn-relayed");
    let parsed = Withdrawal::from_json(str_of(&v, "input").as_bytes()).unwrap();
    assert!(parsed.source().is_some());
    let key = SigningKey::from_seed(&seed(&v));
    let w = builder_from(&parsed).sign_withdrawal(&key).unwrap();
    assert!(w.source().is_some());
    let reason = w.withdrawn();
    let cell_id = w.cell().id();
    let body = |trust: &str| {
        parse(&format!(
            "{{\"outcome\":\"not_covered\",\"receipt\":{},\"trust\":\"{trust}\",\"reason\":{}}}",
            String::from_utf8(w.canonical().to_vec()).unwrap(),
            jcs(&Value::String(reason.to_string()))
        ))
        .to_jcs()
    };
    let req = Request::new(&cell_id, None).unwrap();
    let a = check_answer(404, &body("relayed"), &keys(&v), &req).unwrap();
    assert_eq!((a.outcome, a.trust), (AnswerOutcome::NotCovered, Some(TrustLabel::Relayed)));
    assert!(a.withdrawn.is_some());
    assert_eq!(check_answer(404, &body("primary"), &keys(&v), &req).unwrap_err().code_str(), "E_ENVELOPE");
}

#[test]
fn an_empty_or_over_limit_reason_is_refused_with_the_summary_codes() {
    let (_, parsed, key) = primary();
    let code = |reason: &str| builder_from(&parsed).withdrawn(reason).sign_withdrawal(&key).unwrap_err().code_str();
    assert_eq!(code(""), "E_SCHEMA");
    assert_eq!(code(&"a".repeat(1025)), "E_CANON_LIMIT");
    assert_eq!(code(&"\u{e9}".repeat(513)), "E_CANON_LIMIT");
    assert_eq!(code("a\nb"), "E_CANON_STRING");
    assert_eq!(code("e\u{301}"), "E_CANON_STRING");
    // the limit itself is accepted
    assert!(builder_from(&parsed).withdrawn(&"a".repeat(1024)).sign_withdrawal(&key).is_ok());
    assert!(builder_from(&parsed).withdrawn(&"\u{e9}".repeat(512)).sign_withdrawal(&key).is_ok());
}

#[test]
fn a_withdrawal_with_inputs_cannot_be_built() {
    let (_, parsed, key) = primary();
    let b = builder_from(&parsed).inputs(["a".repeat(64)]);
    assert_eq!(b.sign_withdrawal(&key).unwrap_err().code_str(), "E_SCHEMA");
}

#[test]
fn a_value_and_a_withdrawal_exclude_each_other() {
    let (_, parsed, key) = primary();
    let scalar = datumesh_core::Scalar::from_json(br#"{"type":"number","value":"1.1"}"#).unwrap();
    assert_eq!(builder_from(&parsed).value(scalar.clone()).sign_withdrawal(&key).unwrap_err().code_str(), "E_SCHEMA");
    assert_eq!(builder_from(&parsed).value(scalar).sign(&key).unwrap_err().code_str(), "E_SCHEMA");
}

#[test]
fn a_missing_member_is_e_schema_and_the_other_checks_of_a_stored_receipt_apply() {
    let (_, parsed, key) = primary();
    assert_eq!(ReceiptBuilder::new().withdrawn("x").sign_withdrawal(&key).unwrap_err().code_str(), "E_SCHEMA");
    // publisher against cell.ns, and tx <= asof <= issued
    assert_eq!(
        builder_from(&parsed).publisher("other.example.org").sign_withdrawal(&key).unwrap_err().code_str(),
        "E_PUBLISHER_MISMATCH"
    );
    assert_eq!(
        builder_from(&parsed).tx("2024-03-17T00:00:00.000000Z").sign_withdrawal(&key).unwrap_err().code_str(),
        "E_TIME_ORDER"
    );
    let _ = json::parse(b"{}"); // json is used by the helpers of common
}
