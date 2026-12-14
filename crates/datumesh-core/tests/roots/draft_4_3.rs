//! Draft 4.2's choice 7 (REPORT-draft4.2.md), which no vector pins: errata E18 for a read of 9.7.
//! A read's `value`, `lo` or `hi` of the wrong JSON kind is `E_CANON_TYPE`; a right kind with a
//! wrong spelling stays `E_ROOT_MANIFEST`. Built on the rebuild of `errata.rs`: the example's
//! `values_st0` output, `select` `{pos: {lo: 1, hi: 6}, st: {value: 0}}`, changed and sealed
//! again; the whole-manifest check of 9.7 reads it.

use datumesh_core::json::{self, Value};

use super::errata::{code, example, output, read as read_of, Rebuilt};
use super::support::{ms, object, string};

fn number(t: &str) -> Value {
    json::parse(t.as_bytes()).unwrap()
}

/// The example with `values_st0` reading `value` with this `select`.
fn reading(pos: Value, st: Value) -> Rebuilt {
    let mut r = example();
    let last = r.entries.len() - 1;
    assert_eq!(ms(&r.entries[last], "output"), "values_st0");
    r.entries[last] =
        output("values_st0", vec![read_of("local.invalid/value", object(vec![("pos", pos), ("st", st)]))]);
    r.seal();
    r
}

fn range(lo: Value, hi: Value) -> Value {
    object(vec![("hi", hi), ("lo", lo)])
}

fn exact(v: Value) -> Value {
    object(vec![("value", v)])
}

#[test]
fn e18_control_the_example_read_verifies() {
    let r = reading(range(string("1"), string("6")), exact(string("0")));
    assert_eq!(r.manifest().unwrap(), r.id());
}

/// A read's `value`, `lo` and `hi` as JSON numbers: the kind first, `E_CANON_TYPE`.
#[test]
fn e18_a_read_of_the_wrong_json_kind_is_e_canon_type() {
    let cases = [
        ("value", reading(range(string("1"), string("6")), exact(number("0")))),
        ("lo", reading(range(number("1"), string("6")), exact(string("0")))),
        ("hi", reading(range(string("1"), number("6")), exact(string("0")))),
    ];
    for (what, r) in cases {
        assert_eq!(code(r.manifest()), "E_CANON_TYPE", "a read's {what} as a JSON number");
    }
}

/// The right kind with a spelling that is not canonical gets the key's lexical code (draft 4.3.2 section 3, E18): here both keys are numbers, so E_CANON_NUMBER.
#[test]
fn e18_a_wrong_spelling_in_a_read_gets_the_key_code() {
    let cases = [
        ("value", reading(range(string("1"), string("6")), exact(string("0.0")))),
        ("lo", reading(range(string("01"), string("6")), exact(string("0")))),
        ("hi", reading(range(string("1"), string("6.0")), exact(string("0")))),
    ];
    let got: Vec<(&str, String)> = cases.into_iter().map(|(what, r)| (what, code(r.manifest()).to_string())).collect();
    assert!(got.iter().all(|(_, c)| c == "E_CANON_NUMBER"), "a read's value, lo and hi spelled wrongly: {got:?}");
}
