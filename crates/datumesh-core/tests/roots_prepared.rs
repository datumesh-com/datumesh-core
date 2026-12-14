//! Feature `roots`: the checked-once verifier (commit 2 of the test writer's brief, planner
//! 2026-12-14). Today `roots::verify_receipt(&Held, &receipt)` re-checks the root's dictionaries
//! on every call (about 3.5 us an entry). The API these tests expect, which the implementer
//! builds; the names follow `verify.rs` and `Held` as they are:
//!
//! ```text
//! impl<'a> Held<'a> {
//!     /// Runs every check that does not depend on the receipt, once.
//!     pub fn prepare(self) -> RootResult<PreparedHeld<'a>>;
//! }
//! pub struct PreparedHeld<'a> { .. }
//! impl<'a> PreparedHeld<'a> {
//!     /// The same arguments and the same result as `roots::verify_receipt(&held, receipt)`.
//!     pub fn verify_receipt(&self, receipt: &Value) -> RootResult<String>;
//! }
//! ```
//!
//! Here: for every vector that holds a root (object, job and key documents) and for each of its
//! receipts, `prepare` then `verify_receipt` gives the outcome and the error code (and `cause`)
//! of today's call. A vector that fails at a check `prepare` makes fails at `prepare`, with the
//! code today's call gives. The timing guard is `roots/prepared_timing.rs` (`#[ignore]`d, run in
//! the measure job), and the check that the prepared path does not re-check the dictionaries is
//! `roots_prepared_counter.rs`.
#![cfg(feature = "roots")]

#[path = "roots/support.rs"]
mod support;

use datumesh_core::json::Value;
use datumesh_core::roots::{self, Held, RootResult};
use datumesh_core::Keys;
use support::*;

fn held<'a>(inp: &'a Value, keys: &'a Keys) -> Held<'a> {
    let h = Held::new(m(inp, "object"), m(inp, "job"), keys);
    match inp.get("dictionaries") {
        Some(d) => h.with_dictionaries(d),
        None => h,
    }
}

/// An outcome as a comparable text: the id, or the code with its cause.
fn show(r: RootResult<String>) -> String {
    match r {
        Ok(id) => format!("ok {id}"),
        Err(e) => format!("{} cause {:?}", e.code_str(), e.cause_str()),
    }
}

/// Every receipt a vector gives a root to verify.
fn receipts_of(v: &Value) -> Vec<&Value> {
    let (inp, exp) = (m(v, "input"), m(v, "expect"));
    let mut out: Vec<&Value> = Vec::new();
    out.extend(inp.get("receipt"));
    for list in [inp.get("receipts"), exp.get("receipts")].into_iter().flatten() {
        out.extend(arr(list));
    }
    out
}

fn holds_a_root(v: &Value) -> bool {
    let inp = m(v, "input");
    ["object", "job", "key_documents"].iter().all(|k| inp.get(k).is_some())
}

#[test]
fn prepare_then_verify_gives_todays_outcome_for_every_vector() {
    let all = vectors();
    let (mut roots_seen, mut receipts_seen, mut failed_at_prepare) = (0, 0, 0);
    for v in all.iter().filter(|v| holds_a_root(v)) {
        let inp = m(v, "input");
        let keys = keys_from(m(inp, "key_documents"));
        roots_seen += 1;
        let prepared = held(inp, &keys).prepare();
        let receipts = receipts_of(v);
        if prepared.is_err() {
            failed_at_prepare += 1;
        }
        // A vector that must pass is never refused by `prepare`.
        if let Err(e) = &prepared {
            assert!(
                matches!(m(v, "expect").get("verified"), Some(Value::Bool(false))),
                "{}: prepare refused a vector that must pass: {} ({e})",
                id(v),
                e.code_str()
            );
        }
        for r in receipts {
            receipts_seen += 1;
            let today = roots::verify_receipt(&held(inp, &keys), r);
            match &prepared {
                Ok(p) => assert_eq!(show(p.verify_receipt(r)), show(today), "{}: prepared path", id(v)),
                Err(e) => {
                    // The failure of `prepare` is the code today's call gives, whatever the receipt.
                    let t = today.expect_err(&format!("{}: prepare refused but today's call passes", id(v)));
                    assert_eq!(
                        (e.code_str(), e.cause_str()),
                        (t.code_str(), t.cause_str()),
                        "{}: prepare's code is today's",
                        id(v)
                    );
                }
            }
        }
    }
    // The pins are written here, never read from the vectors: draft 4.3.2's vectors that hold a
    // root, and the receipts they give; a vector dropped from the copy fails here.
    assert_eq!(roots_seen, 96, "vectors with a root");
    assert_eq!(receipts_seen, 155, "receipts: 96 vectors, 57 of them the example's");
    assert!(failed_at_prepare > 0, "some vector is refused by prepare itself");
}

/// The example's 57 receipts, every one through one `prepare`, and the same in any order.
#[test]
fn one_prepare_serves_every_receipt_of_the_example() {
    let all = vectors();
    let x = by_id(&all, "result/example");
    let inp = m(x, "input");
    let keys = keys_from(m(inp, "key_documents"));
    let oid = ms(m(x, "expect"), "object_id");
    let p = held(inp, &keys).prepare().unwrap_or_else(|e| panic!("prepare: {e}"));
    let receipts = arr(m(m(x, "expect"), "receipts"));
    assert_eq!(receipts.len(), 57);
    for r in receipts.iter().chain(receipts.iter().rev()) {
        assert_eq!(p.verify_receipt(r).unwrap(), oid);
    }
}

/// A wrong receipt does not poison the prepared value: the next call is as if it were the first.
#[test]
fn a_refused_receipt_leaves_the_prepared_value_usable() {
    let all = vectors();
    let (good, bad) = (by_id(&all, "result/example"), by_id(&all, "result/bad-wrong-value"));
    let inp = m(good, "input");
    let keys = keys_from(m(inp, "key_documents"));
    let p = held(inp, &keys).prepare().unwrap();
    let r0 = &arr(m(m(good, "expect"), "receipts"))[0];
    let bad_inp = m(bad, "input");
    let want = ms(m(bad, "expect"), "code");
    assert_eq!(p.verify_receipt(r0).unwrap(), ms(m(good, "expect"), "object_id"));
    let e = p.verify_receipt(m(bad_inp, "receipt")).unwrap_err();
    assert_eq!(e.code_str(), want);
    assert_eq!(p.verify_receipt(r0).unwrap(), ms(m(good, "expect"), "object_id"));
}
