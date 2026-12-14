//! Features `roots`, `sign` and `test-switches`: one dictionary, two type lists. The checked-once
//! verifier keeps the result of a dictionary's check by (root, types, entries), so two receipts
//! that name the same dictionary with different type lists each get their own check and their
//! own outcome. This is a binary of its own, with one test, because it reads a process-wide
//! counter.
//!
//! The root is the example's, with two computed functions added, `da` and `db`, each of three
//! cells over the same dictionary (the example's `hold` dictionary, the root of three numbers).
//! `da` names it with the types it was built with, so its receipt passes; `db` names it with
//! `["string"]`, a lexically valid list, so its receipt fails the dictionary check.
#![cfg(feature = "roots")]
#![cfg(feature = "sign")]
#![cfg(feature = "test-switches")]

#[path = "roots/support.rs"]
mod support;

#[path = "roots/rebuilt.rs"]
mod rebuilt;

use std::sync::atomic::Ordering::Relaxed;

use datumesh_core::json::Value;
use datumesh_core::roots::{self, cell_leaf, Held, PreparedHeld, RootResult, DICTIONARY_CHECKS};
use rebuilt::*;
use support::*;

const HOLD: &str = "local.invalid/hold";

fn hexes(p: &[[u8; 32]]) -> Value {
    Value::Array(p.iter().map(|x| string(&to_hex(x))).collect())
}

/// The example's `hold` entry's dictionary: its root and its (number) entries.
fn hold_dictionary(r: &Rebuilt) -> (String, Value) {
    let e = r.entries.iter().find(|e| ms(e, "function") == HOLD).expect("hold");
    let d = m(&arr(m(e, "groups"))[0], "dictionary");
    let root = ms(d, "root").to_string();
    let list = m(&r.dictionaries, &root).clone();
    (root, list)
}

/// A computed function of three cells over the dictionary, named with `types`. Adds it to the
/// job, the entries and the tops. Returns the cells' leaves.
fn add_function(r: &mut Rebuilt, name: &str, root: &str, types: &[&str]) -> Vec<[u8; 32]> {
    let (_, list) = hold_dictionary(r);
    let nf = r.functions();
    let base: u64 = r.entries[..nf].iter().map(|e| int(m(e, "parts"))).sum();
    let hash = "6".repeat(64);
    let mut fs = arr(m(&r.job, "functions")).to_vec();
    fs.push(object(vec![("fn_hash", string(&hash)), ("name", string(name)), ("role", string("computed"))]));
    r.job = with(&r.job, "functions", Value::Array(fs));
    let group = object(vec![
        (
            "dictionary",
            object(vec![
                ("entries", string("3")),
                ("from", object(vec![("function", string(HOLD)), ("keys", Value::Array(vec![string("st")]))])),
                ("root", string(root)),
                ("types", Value::Array(types.iter().map(|t| string(t)).collect())),
            ]),
        ),
        ("keys", Value::Array(vec![string("k")])),
    ]);
    let entry = object(vec![
        ("base", string(&base.to_string())),
        ("fn_hash", string(&hash)),
        ("function", string(name)),
        ("groups", Value::Array(vec![group])),
        ("parts", string("1")),
        ("role", string("computed")),
        ("size", string("3")),
        ("tree", string("plain")),
        ("type", string("number")),
    ]);
    r.entries.insert(nf, entry.clone());
    let leaves: Vec<[u8; 32]> =
        (0..3).map(|c| cell_leaf(name, &args(types[0], &list, c), "number", &string("1")).unwrap()).collect();
    let mut top = vec![0x05];
    top.extend_from_slice(&entry_hash(&entry));
    top.extend_from_slice(&0u32.to_le_bytes());
    top.extend_from_slice(&mth(&leaves));
    r.tops.push(h(&top));
    leaves
}

fn args(ty: &str, list: &Value, c: usize) -> Value {
    let key = &arr(&arr(list)[c])[0];
    Value::Array(vec![object(vec![("name", string("k")), ("type", string(ty)), ("value", key.clone())])])
}

/// The receipt of cell `c` of `name`, once the root is sealed.
fn receipt(r: &Rebuilt, name: &str, leaves: &[[u8; 32]], ty: &str, c: usize) -> Value {
    let nf = r.functions();
    let at = r.entries[..nf].iter().position(|e| ms(e, "function") == name).expect("function");
    let (_, list) = hold_dictionary(r);
    let rc = object(vec![
        ("function", string(name)),
        ("args", args(ty, &list, c)),
        ("type", string("number")),
        ("value", string("1")),
        ("entry", r.entries[at].clone()),
        ("entry_index", string(&at.to_string())),
        ("index", string(&c.to_string())),
        ("part", string("0")),
        ("part_path", hexes(&proof(leaves, c))),
        ("manifest_path", Value::Array(Vec::new())),
        ("top_path", Value::Array(Vec::new())),
    ]);
    r.repath(&rc)
}

fn show(r: RootResult<String>) -> String {
    match r {
        Ok(id) => format!("ok {id}"),
        Err(e) => format!("{} cause {:?}", e.code_str(), e.cause_str()),
    }
}

fn prepared<'a>(r: &'a Rebuilt, keys: &'a datumesh_core::Keys) -> PreparedHeld<'a> {
    Held::new(&r.object, &r.job, keys).with_dictionaries(&r.dictionaries).prepare().unwrap()
}

#[test]
fn one_dictionary_two_type_lists_two_checks_two_outcomes() {
    let mut r = example();
    let (root, _) = hold_dictionary(&r);
    let la = add_function(&mut r, "local.invalid/da", &root, &["number"]);
    let lb = add_function(&mut r, "local.invalid/db", &root, &["string"]);
    r.seal();
    let id = r.id();
    let good = receipt(&r, "local.invalid/da", &la, "number", 1);
    let bad = receipt(&r, "local.invalid/db", &lb, "string", 1);

    // Today's path, receipt by receipt: the first passes, the second fails the dictionary.
    assert_eq!(show(r.verify(&good)), format!("ok {id}"), "the control: the good receipt passes");
    let today_bad = show(r.verify(&bad));
    assert!(today_bad.starts_with("E_ROOT_DICT"), "the other type list fails the dictionary: {today_bad}");
    // The two entries name one dictionary with two type lists.
    let (dg, db) = (
        m(&arr(m(m(&good, "entry"), "groups"))[0], "dictionary"),
        m(&arr(m(m(&bad, "entry"), "groups"))[0], "dictionary"),
    );
    assert_eq!(ms(dg, "root"), ms(db, "root"));
    assert_ne!(m(dg, "types"), m(db, "types"));

    let keys = r.keys();
    for order in [[&good, &bad], [&bad, &good]] {
        let c0 = DICTIONARY_CHECKS.load(Relaxed);
        let p = prepared(&r, &keys);
        for rc in order {
            let want = if std::ptr::eq(rc, &good) { format!("ok {id}") } else { today_bad.clone() };
            assert_eq!(show(p.verify_receipt(rc)), want, "each receipt has its own outcome");
        }
        assert_eq!(DICTIONARY_CHECKS.load(Relaxed) - c0, 2, "two dictionary checks, one a type list");
        // A second pass: the outcomes are kept, the error too, and nothing is checked again.
        for rc in order {
            let want = if std::ptr::eq(rc, &good) { format!("ok {id}") } else { today_bad.clone() };
            assert_eq!(show(p.verify_receipt(rc)), want);
        }
        assert_eq!(DICTIONARY_CHECKS.load(Relaxed) - c0, 2, "a second pass checks none");
    }
    let _ = roots::verify_receipt; // the control above is `Rebuilt::verify`, which calls it
}
