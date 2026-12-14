//! Commit 2 (checked-once verifier): the timing guard. A root whose `hold` input has a
//! dictionary of 1,600 entries (the example's three plus 1,597 more), built on the rebuild of
//! `errata.rs`, so the object is sealed and signed again under the test key. Only the receipt of
//! `hold` at index 0 is made to verify; the other parts' top leaves are placeholders (the
//! whole-manifest check is not run on it).
//!
//! The guard is `#[ignore]`d: it runs in the measure job, so CI timing noise cannot fail the
//! suite. Run it with `cargo test -p datumesh-core --features roots,sign -- --ignored prepared`.

use std::time::Instant;

use datumesh_core::json::Value;
use datumesh_core::receipt_hash;
use datumesh_core::roots::{self, Held};

use super::errata::*;
use super::support::*;

const HOLD: &str = "local.invalid/hold";
/// The example's `hold` dictionary has 3 entries; this one has 1,600.
pub(crate) const ENTRIES: usize = 1600;

/// The example with `hold`'s dictionary grown to `ENTRIES` values, and the receipt of `hold` at
/// index 0 with its paths rebuilt for the new trees.
pub(crate) fn big_root() -> (Rebuilt, Value) {
    let mut r = example();
    let old = r.receipt(HOLD, 0);
    let mut values: Vec<String> = vec!["0".into(), "7".into(), "1000000".into()];
    values.extend((1..=ENTRIES - 3).map(|k| (1_000_000 + k).to_string()));
    let list: Vec<Value> = values.iter().map(|v| Value::Array(vec![string(v)])).collect();
    let leaves: Vec<[u8; 32]> = values
        .iter()
        .enumerate()
        .map(|(code, v)| roots::dictionary_entry(code as u32, &[("number", &string(v))]).expect("leaf"))
        .collect();
    let root = to_hex(&mth(&leaves));
    let old_root = ms(m(&arr(m(&old, "entry").get("groups").unwrap())[0], "dictionary"), "root").to_string();
    r.dictionaries = Value::Object(
        r.dictionaries
            .as_object()
            .unwrap()
            .iter()
            .filter(|(k, _)| *k != old_root)
            .cloned()
            .chain([(root.clone(), Value::Array(list))])
            .collect(),
    );

    // The entry: a bigger dictionary, size and parts (P = 4); later entries move up in base.
    let at = 2;
    assert_eq!(ms(&r.entries[at], "function"), HOLD);
    let parts = ENTRIES.div_ceil(4);
    let g = &arr(m(&r.entries[at], "groups"))[0];
    let d = with(&with(m(g, "dictionary"), "entries", string(&ENTRIES.to_string())), "root", string(&root));
    let g = with(g, "dictionary", d);
    let e = with(
        &with(&with(&r.entries[at], "groups", Value::Array(vec![g])), "size", string(&ENTRIES.to_string())),
        "parts",
        string(&parts.to_string()),
    );
    r.entries[at] = e;
    let grown = (parts - 1) as u64;
    let nf = r.functions();
    for e in &mut r.entries[at + 1..nf] {
        let base = int(m(e, "base")) + grown;
        *e = with(e, "base", string(&base.to_string()));
    }
    // The tops: the one part the receipt uses is computed, the rest are placeholders.
    let eh = entry_hash(&r.entries[at]);
    let leaf0 = {
        let rh = receipt_hash(&m(&old, "receipt").to_jcs()).expect("receipt hash");
        roots::input_leaf(&hex32(&rh))
    };
    let (l1, l2) = (hex32(s(&arr(m(&old, "part_path"))[0])), hex32(s(&arr(m(&old, "part_path"))[1])));
    let l3 = h(b"a leaf of a cell that is never verified");
    let right = node(&l2, &l3);
    let top_h = node(&node(&leaf0, &l1), &right);
    let mut tl = vec![0x05];
    tl.extend_from_slice(&eh);
    tl.extend_from_slice(&0u32.to_le_bytes());
    tl.extend_from_slice(&top_h);
    let base = int(m(&r.entries[at], "base")) as usize;
    let mut tops: Vec<[u8; 32]> = r.tops[..base].to_vec();
    tops.push(h(&tl));
    tops.extend((1..parts).map(|j| h(format!("placeholder top {j}").as_bytes())));
    tops.extend_from_slice(&r.tops[base + 1..]);
    r.tops = tops;
    r.seal();

    let mut receipt = with(&old, "entry", r.entries[at].clone());
    receipt = with(&receipt, "part_path", Value::Array(vec![string(&to_hex(&l1)), string(&to_hex(&right))]));
    let receipt = r.repath(&receipt);
    (r, receipt)
}

/// The control: the big root is a valid root for the receipt, by the path the verifier has today.
#[test]
fn prepared_timing_control_the_big_root_verifies_a_receipt() {
    let (r, receipt) = big_root();
    assert!(
        arr(r.dictionaries.as_object().unwrap().iter().map(|(_, v)| v).max_by_key(|v| arr(v).len()).unwrap()).len()
            >= 1500
    );
    assert_eq!(r.verify(&receipt).unwrap(), r.id());
}

/// 1,000 receipts, one `prepare`: under 0.5 ms a receipt on average. Today's path re-checks the
/// dictionary on every call (about 3.5 us an entry, 5.6 ms for 1,600 entries).
#[test]
#[ignore = "timing: runs in the measure job, so CI noise cannot fail the suite"]
fn prepared_timing_1000_receipts_under_half_a_millisecond_each() {
    let (r, receipt) = big_root();
    let keys = r.keys();
    let prepared = Held::new(&r.object, &r.job, &keys)
        .with_dictionaries(&r.dictionaries)
        .prepare()
        .unwrap_or_else(|e| panic!("prepare: {e}"));
    let id = r.id();
    assert_eq!(prepared.verify_receipt(&receipt).unwrap(), id, "warm-up, and the result is right");
    let start = Instant::now();
    for _ in 0..1000 {
        assert_eq!(prepared.verify_receipt(&receipt).unwrap(), id);
    }
    let each = start.elapsed().as_secs_f64() * 1000.0 / 1000.0;
    assert!(each < 0.5, "{each:.3} ms a receipt on average, want under 0.5");
}
