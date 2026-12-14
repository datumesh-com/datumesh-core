//! Feature `roots`: the prepared path does not check the dictionaries per receipt. This is a
//! binary of its own, with one test, because it reads a process-wide counter.
//!
//! THE SEAM (the implementer builds it; it is the only way to see the count from a test):
//!
//! ```text
//! // in roots/form.rs, first line of `dictionary_entries` (the check that today runs per receipt):
//! #[doc(hidden)] pub static DICTIONARY_CHECKS: AtomicU64 = AtomicU64::new(0);   // fetch_add(1, Relaxed)
//! // re-exported as `roots::DICTIONARY_CHECKS`.
//! ```
//!
//! A `#[cfg(test)]` counter would not do: integration tests link the library as a normal
//! dependency, where `cfg(test)` is off. So the implementer compiles `roots::DICTIONARY_CHECKS`
//! (`#[doc(hidden)]`, one relaxed atomic add a call) only under the cargo feature
//! `test-switches`, which is not in `default`. Run with `--features roots,sign,test-switches`.
#![cfg(feature = "test-switches")]
#![cfg(feature = "roots")]

#[path = "roots/support.rs"]
mod support;

use std::sync::atomic::Ordering::Relaxed;

use datumesh_core::roots::{self, Held, DICTIONARY_CHECKS};
use support::*;

#[test]
fn the_prepared_path_checks_the_dictionaries_once_not_per_receipt() {
    let all = vectors();
    let x = by_id(&all, "result/example");
    let inp = m(x, "input");
    let keys = keys_from(m(inp, "key_documents"));
    let dicts = m(inp, "dictionaries");
    let held = || Held::new(m(inp, "object"), m(inp, "job"), &keys).with_dictionaries(dicts);
    let receipts = arr(m(m(x, "expect"), "receipts"));
    let n = receipts.len() as u64;
    assert_eq!(n, 57);

    // Control: today's path checks the receipt's dictionaries on every call. The example's
    // receipts of functions with a dictionary group are counted, so the count is at least one
    // a call for those and zero for the rest.
    let c0 = DICTIONARY_CHECKS.load(Relaxed);
    for r in receipts {
        roots::verify_receipt(&held(), r).unwrap();
    }
    let per_call = DICTIONARY_CHECKS.load(Relaxed) - c0;
    assert!(per_call >= n / 2, "the control: today's path counted {per_call} dictionary checks in {n} calls");

    // The distinct dictionaries the receipts name, counted from their entries (a dictionary is
    // its root, its types and its entries).
    let mut named = std::collections::BTreeSet::new();
    for r in receipts {
        for g in arr(m(m(r, "entry"), "groups")) {
            if let Some(d) = g.get("dictionary") {
                named.insert((ms(d, "root").to_string(), m(d, "types").to_jcs(), ms(d, "entries").to_string()));
            }
        }
    }
    let distinct = named.len() as u64;
    assert!(distinct >= 1, "the example's receipts name dictionaries");

    // Prepare does the object and job checks, and may check no dictionary. Each dictionary is
    // checked the first time a receipt names it, so over all the verifications the count grows
    // by at most one a distinct dictionary.
    let c1 = DICTIONARY_CHECKS.load(Relaxed);
    let prepared = held().prepare().unwrap();
    let c2 = DICTIONARY_CHECKS.load(Relaxed);
    assert!(c2 - c1 <= distinct, "prepare alone checked {} dictionaries of {distinct}", c2 - c1);
    for r in receipts {
        prepared.verify_receipt(r).unwrap();
    }
    let c3 = DICTIONARY_CHECKS.load(Relaxed);
    let grown = c3 - c1;
    assert!(grown <= distinct, "{grown} dictionary checks for {distinct} distinct dictionaries");
    assert!(grown < per_call, "one check a dictionary is fewer than one a call ({grown} against {per_call})");

    // A second pass over the same receipts adds none.
    for r in receipts {
        prepared.verify_receipt(r).unwrap();
    }
    assert_eq!(DICTIONARY_CHECKS.load(Relaxed), c3, "a second pass of {n} prepared verifications, no dictionary check");
}
