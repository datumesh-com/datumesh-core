//! Feature `roots`: draft 4.3.2's M4 (as 4.3, with the claim named and checked as 4.3.2 says), the full key set check as an option of the audit and the
//! optional claim in an input's entry (REPORT-draft4.3.md, choices 1 to 4, and REPORT-draft4.3.2.md; SPEC 5.4, 5.7, 9.6).
//! The ten `audit/*key-set*` vectors run in `roots_vectors.rs`; here is what they do not pin.
//!
//! The API these tests expect (the implementer exposes exactly these names):
//!
//! ```text
//! pub const WHOLE_KEY_SET_MEMBER: &str;     // the claim's member name; 4.3.2 fixes it: "all_rows_traced"
//! #[derive(Clone, Copy, Debug, Default)]
//! pub struct AuditOptions { .. }             // Default: every option off
//! impl AuditOptions { pub fn with_full_key_set(self, on: bool) -> AuditOptions; }
//! #[derive(Clone, Copy, Debug, PartialEq, Eq)]
//! pub enum KeySetClaim { NotTested, Tested, FirstParty }   // as_str(): "not tested" | "tested" | "first party"
//! pub fn check_key_set(entry: &Value, dictionaries: &Value, publisher_keys: &Value,
//!     publisher: &str, first_party: &str, options: &AuditOptions) -> RootResult<Option<KeySetClaim>>;
//! ```
//!
//! `check_key_set` audits one input function's entry against the publisher's whole stored key
//! set as of `asof` (a list of `{name: {type, value}}`, as the vectors give it). `Ok(None)`: the
//! entry carries no claim. Every test reaches the member name through the one constant, and
//! `the_claims_member_name_is_all_rows_traced` pins the constant to the final spelling.
#![cfg(feature = "roots")]

#[path = "roots/support.rs"]
mod support;

use datumesh_core::json::{self, Value};
use datumesh_core::roots::{self, AuditOptions, KeySetClaim, RootResult, WHOLE_KEY_SET_MEMBER};
use support::*;

fn code<T: core::fmt::Debug>(r: RootResult<T>) -> String {
    match r {
        Ok(v) => format!("not refused: {v:?}"),
        Err(e) => e.code_str().to_string(),
    }
}

/// A key-set vector's input.
fn input(id: &str) -> Value {
    m(by_id(&vectors(), id), "input").clone()
}

fn audit(inp: &Value, publisher: &str, options: AuditOptions) -> RootResult<Option<KeySetClaim>> {
    roots::check_key_set(
        m(inp, "entry"),
        m(inp, "dictionaries"),
        m(inp, "publisher_keys"),
        publisher,
        ms(inp, "first_party"),
        &options,
    )
}

fn on() -> AuditOptions {
    AuditOptions::default().with_full_key_set(true)
}

/// 4.3.2: the claim's name is final, `all_rows_traced`, and it is written once, in the constant.
/// The vectors spell it out; the constant must be that spelling, and it must be the only member the
/// claiming entry has beyond the entry without it.
#[test]
fn the_claims_member_name_is_all_rows_traced() {
    assert_eq!(WHOLE_KEY_SET_MEMBER, "all_rows_traced", "4.3.2: the name is final (it was whole_key_set)");
    let claiming = input("audit/key-set-claim");
    assert!(m(&claiming, "entry").get("all_rows_traced").is_some());
    assert!(m(&claiming, "entry").get("whole_key_set").is_none(), "the old name is gone from the vectors");
    // The old name is no longer a legal member of an input's entry.
    let r = input("result/key-set-claim");
    let part_bits = int(m(m(&r, "object"), "part_bits")) as u32;
    let entry = without(m(&claiming, "entry"), &["all_rows_traced"]);
    assert_eq!(
        code(roots::check_entry(&with(&entry, "whole_key_set", Value::Bool(true)), part_bits)),
        "E_ROOT_MANIFEST"
    );
}

#[test]
fn the_claims_member_name_is_one_constant_and_the_vectors_spell_it() {
    let (with, without) = (input("audit/key-set-claim"), input("audit/key-set-option-off"));
    let names =
        |i: &Value| -> Vec<String> { m(i, "entry").as_object().unwrap().iter().map(|(k, _)| k.clone()).collect() };
    let extra: Vec<String> = names(&with).into_iter().filter(|k| !names(&without).contains(k)).collect();
    assert_eq!(extra, [WHOLE_KEY_SET_MEMBER], "the member the claiming entry adds");
    assert!(m(m(&with, "entry"), WHOLE_KEY_SET_MEMBER) == &Value::Bool(true));
    let r = input("result/key-set-claim");
    assert!(m(m(&r, "receipt"), "entry").get(WHOLE_KEY_SET_MEMBER).is_some(), "a result's entry carries it too");
}

/// The option belongs to the audit call and is off by default (REPORT-draft4.3.md, point 5; the
/// vectors' `options.full_key_set`). With the defaults, the input of
/// `bad-key-set-dictionary-incomplete` (4.3.2's name for 4.3's `bad-key-set-option-on`) passes; with the option on it is refused; and a false claim is accepted as a claim and not
/// tested.
#[test]
fn the_option_is_off_by_default_and_belongs_to_the_audit_call() {
    let leaves_out = input("audit/bad-key-set-dictionary-incomplete");
    assert_eq!(audit(&leaves_out, ms(&leaves_out, "publisher"), AuditOptions::default()).unwrap(), None);
    assert_eq!(code(audit(&leaves_out, ms(&leaves_out, "publisher"), on())), "E_ROOT_DICT");
    let off_again = AuditOptions::default().with_full_key_set(true).with_full_key_set(false);
    assert_eq!(audit(&leaves_out, ms(&leaves_out, "publisher"), off_again).unwrap(), None);

    let false_claim = input("audit/bad-key-set-claim-false");
    let p = ms(&false_claim, "publisher");
    assert_eq!(audit(&false_claim, p, AuditOptions::default()).unwrap(), Some(KeySetClaim::NotTested));
    assert_eq!(code(audit(&false_claim, p, on())), "E_ROOT_DICT", "4.3 choice 3: E_ROOT_DICT, ranges only");
}

/// 4.3 choice 4: the standing of a claim, as the report names it. The same entry and keys give
/// `tested` for another publisher, and `first party` where the publisher is the first party.
#[test]
fn the_claims_standing_is_reported() {
    let c = input("audit/key-set-claim");
    let p = ms(&c, "publisher");
    assert_ne!(p, ms(&c, "first_party"));
    assert_eq!(audit(&c, p, on()).unwrap(), Some(KeySetClaim::Tested));
    assert_eq!(audit(&c, p, AuditOptions::default()).unwrap(), Some(KeySetClaim::NotTested));
    assert_eq!(audit(&c, ms(&c, "first_party"), on()).unwrap(), Some(KeySetClaim::FirstParty));
    let words: Vec<&str> =
        [KeySetClaim::NotTested, KeySetClaim::Tested, KeySetClaim::FirstParty].map(|c| c.as_str()).to_vec();
    assert_eq!(words, ["not tested", "tested", "first party"]);
}

/// 4.3 choice 3 and the rule of 9.6: without the claim, an input commits exactly the stored keys
/// inside its regular ranges, so a key stored inside the range but missing from the root is
/// refused with the option on (and passes with it off), and a stored key outside the ranges is
/// no fault.
#[test]
fn without_the_claim_the_stored_keys_of_the_ranges_are_committed() {
    let sel = input("audit/key-set-selection-by-range");
    let p = ms(&sel, "publisher");
    assert_eq!(audit(&sel, p, on()).unwrap(), None);
    // The entry commits pos 1..6. A stored key list without pos 3 leaves a committed key the
    // publisher does not hold, which only the option notices.
    let keys: Vec<Value> = arr(m(&sel, "publisher_keys"))
        .iter()
        .filter(|k| m(m(k, "pos"), "value").as_str() != Some("3"))
        .cloned()
        .collect();
    assert_eq!(keys.len(), 7);
    let fewer = with(&sel, "publisher_keys", Value::Array(keys));
    assert_eq!(code(audit(&fewer, p, on())), "E_ROOT_DICT");
    assert_eq!(audit(&fewer, p, AuditOptions::default()).unwrap(), None);
}

/// 4.3 choice 2: only the JSON `true` is legal in an input entry; the member `false`, a string,
/// a number, `null`, a list or an object is `E_ROOT_MANIFEST`, and so is the claim on a computed
/// entry. The vectors cover the string, `false` and the computed entry in a whole result; this is
/// the form check alone (`check_entry`), and the control.
#[test]
fn only_true_is_a_legal_claim() {
    let r = input("result/key-set-claim");
    let part_bits = int(m(m(&r, "object"), "part_bits")) as u32;
    let entry = without(m(&input("audit/key-set-claim"), "entry"), &[WHOLE_KEY_SET_MEMBER]);
    roots::check_entry(&entry, part_bits).unwrap_or_else(|e| panic!("control, no claim: {e}"));
    let claim = |v: Value| with(&entry, WHOLE_KEY_SET_MEMBER, v);
    roots::check_entry(&claim(Value::Bool(true)), part_bits).unwrap_or_else(|e| panic!("the claim true: {e}"));
    let parse = |t: &str| json::parse(t.as_bytes()).unwrap();
    for (what, v) in [
        ("false", Value::Bool(false)),
        ("\"true\"", string("true")),
        ("1", parse("1")),
        ("null", Value::Null),
        ("[true]", Value::Array(vec![Value::Bool(true)])),
        ("{}", Value::Object(vec![])),
    ] {
        assert_eq!(code(roots::check_entry(&claim(v), part_bits)), "E_ROOT_MANIFEST", "{what}");
    }
}

/// 4.3.2: with the option on and no claim, a dictionary group does not narrow the set. A
/// dictionary that holds every stored value passes; one that leaves a stored value out is
/// `E_ROOT_DICT`; with the option off both pass.
#[test]
fn a_dictionary_group_does_not_narrow_the_set() {
    let (complete, incomplete) =
        (input("audit/key-set-dictionary-complete"), input("audit/bad-key-set-dictionary-incomplete"));
    let p = ms(&complete, "publisher");
    assert_eq!(audit(&complete, p, on()).unwrap(), None);
    assert_eq!(code(audit(&incomplete, ms(&incomplete, "publisher"), on())), "E_ROOT_DICT");
    assert_eq!(audit(&incomplete, ms(&incomplete, "publisher"), AuditOptions::default()).unwrap(), None);
    // The incomplete case is the complete one plus one stored key that the dictionary lacks.
    assert_eq!(arr(m(&incomplete, "publisher_keys")).len(), arr(m(&complete, "publisher_keys")).len() + 1);
}

/// 4.3.2: a key the publisher does not store is refused with the option on.
#[test]
fn a_committed_key_the_publisher_does_not_store_is_refused() {
    let v = input("audit/bad-key-set-not-stored");
    let p = ms(&v, "publisher");
    assert_eq!(code(audit(&v, p, on())), "E_ROOT_DICT");
    assert_eq!(audit(&v, p, AuditOptions::default()).unwrap(), None);
}

/// 4.3.2: a first party's claim is reported as `first party` and never tested, whatever the
/// publisher stores, with the option on or off. Another publisher's claim on the same entry and
/// keys is tested (and refused where it is untrue).
#[test]
fn a_first_partys_claim_is_never_tested() {
    let untrue = input("audit/key-set-claim-first-party-false");
    let fp = ms(&untrue, "first_party");
    assert_eq!(ms(&untrue, "publisher"), fp);
    // The stored keys hold a row the entry does not commit: the claim is untrue.
    assert_eq!(audit(&untrue, fp, on()).unwrap(), Some(KeySetClaim::FirstParty));
    assert_eq!(audit(&untrue, fp, AuditOptions::default()).unwrap(), Some(KeySetClaim::FirstParty));
    assert_eq!(code(audit(&untrue, "data.example.org", on())), "E_ROOT_DICT", "tested, and found untrue");
    // No stored keys at all: still not tested.
    let empty = with(&untrue, "publisher_keys", Value::Array(vec![]));
    assert_eq!(audit(&empty, fp, on()).unwrap(), Some(KeySetClaim::FirstParty));
}

/// 4.3.2: the member `false` is refused at the form check (`E_ROOT_MANIFEST`), also in the entry
/// of a first party, which the form check does not know; `true` passes it.
#[test]
fn false_is_refused_at_the_form_check_not_by_the_audit() {
    let r = input("result/key-set-claim");
    let part_bits = int(m(m(&r, "object"), "part_bits")) as u32;
    for id in ["audit/key-set-claim", "audit/key-set-claim-first-party", "audit/key-set-claim-first-party-false"] {
        let entry = m(&input(id), "entry").clone();
        roots::check_entry(&entry, part_bits).unwrap_or_else(|e| panic!("{id}: true is legal: {e}"));
        let falsed = with(&entry, WHOLE_KEY_SET_MEMBER, Value::Bool(false));
        assert_eq!(code(roots::check_entry(&falsed, part_bits)), "E_ROOT_MANIFEST", "{id} with false");
    }
}
