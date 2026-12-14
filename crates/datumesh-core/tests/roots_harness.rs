//! Feature `roots`: what the other `roots` tests take for granted about the copied draft 4.3.2,
//! checked with the core that exists since 0.4.0 and without `datumesh_core::roots`. So it runs
//! before the module is written (`cargo test --features roots --test roots_harness`):
//!
//! - the three copied files are the ones the README lists, by SHA-256;
//! - `vectors.json` is strict JSON (SPEC 6.1) as core reads it, and its key documents are
//!   accepted by core;
//! - the vectors' own structure is reproduced with core's JCS and SHA-256 and the small tree of
//!   `roots/support.rs`: the root object's signature is over the JCS of the object without
//!   `sig` and `time`, the job hash, `manifest_root`, `root`, `inputs_root`, every receipt's
//!   manifest and top paths. The errata tests rebuild results with the same helpers, so this is
//!   what makes their inputs right;
//! - the input receipts verify with core's SPEC 10.1 verifier, as 9.1 step 7 asks;
//! - `hand.json`'s preimages are section 11's blocks and hash to the vectors' leaves.
#![cfg(feature = "roots")]

#[path = "roots/support.rs"]
mod support;

use datumesh_core::json::Value;
use datumesh_core::{receipt_hash, sha256_hex, verify, verify_ed25519, Level};
use support::*;

#[test]
fn draft_files_are_the_listed_bytes() {
    for (rel, want) in FILES {
        assert_eq!(sha256_hex(&read(rel)), want, "{rel}");
    }
}

#[test]
fn vectors_parse_strictly() {
    let v = vectors();
    assert_eq!(v.len(), 253);
    let ids: std::collections::BTreeSet<&str> = v.iter().map(id).collect();
    assert_eq!(ids.len(), 253, "ids are distinct");
}

#[test]
fn result_examples_rebuild_with_core() {
    let v = vectors();
    for rid in ["result/example", "result/no-inputs"] {
        let x = by_id(&v, rid);
        let (inp, exp) = (m(x, "input"), m(x, "expect"));
        let (o, j) = (m(inp, "object"), m(inp, "job"));
        let keys = keys_from(m(inp, "key_documents"));

        // 8.1, 8.2: the id and the signature, over the JCS of the object without sig and time.
        let body = object_body(o);
        assert_eq!(sha256_hex(&body), ms(exp, "object_id"), "{rid} id");
        let (host, kid) = ms(o, "computed_by").split_once('#').unwrap();
        let key = keys.get(host).expect("first party's key document").key(kid).expect("key").clone();
        let sig: [u8; 64] = hex(ms(o, "sig")).try_into().unwrap();
        assert!(verify_ed25519(&key.public, &body, &sig), "{rid} signature over JCS");

        // 8.3: the job hash.
        assert_eq!(sha256_hex(&j.to_jcs()), ms(o, "job"), "{rid} job");
        assert_eq!(ms(exp, "job_hash"), ms(o, "job"));

        // 5.4: the manifest root.
        let entries = arr(m(exp, "entries"));
        let hashes: Vec<[u8; 32]> = entries.iter().map(entry_hash).collect();
        assert_eq!(to_hex(&mth(&hashes)), ms(o, "manifest_root"), "{rid} manifest_root");
        assert_eq!(entries.len().to_string(), ms(o, "entries"));

        // 6.3: root and inputs_root over the top leaves.
        let tops: Vec<[u8; 32]> = arr(m(exp, "top_leaves")).iter().map(|t| hex32(s(t))).collect();
        assert_eq!(to_hex(&mth(&tops)), ms(o, "root"), "{rid} root");
        let fs = arr(m(j, "functions"));
        let mut ninp = 0;
        for (f, e) in fs.iter().zip(entries) {
            if ms(f, "role") == "input" {
                ninp += int(m(e, "parts")) as usize;
            }
        }
        let inputs_root = if ninp == 0 { h(b"") } else { mth(&tops[..ninp]) };
        assert_eq!(to_hex(&inputs_root), ms(o, "inputs_root"), "{rid} inputs_root");

        // 9.1: every receipt's manifest path and top path are RFC 9162 proofs of these trees,
        // and every input receipt verifies by SPEC 10.1.
        let p = 1u64 << int(m(o, "part_bits"));
        for r in arr(m(exp, "receipts")) {
            let ei = int(m(r, "entry_index")) as usize;
            let mp: Vec<String> = proof(&hashes, ei).iter().map(|x| to_hex(x)).collect();
            let got: Vec<&str> = arr(m(r, "manifest_path")).iter().map(s).collect();
            assert_eq!(got, mp, "{rid} manifest path");
            let e = m(r, "entry");
            let top = (int(m(e, "base")) + int(m(r, "index")) / p) as usize;
            let tp: Vec<String> = proof(&tops, top).iter().map(|x| to_hex(x)).collect();
            let got: Vec<&str> = arr(m(r, "top_path")).iter().map(s).collect();
            assert_eq!(got, tp, "{rid} top path");
            if let Some(rc) = r.get("receipt") {
                let res = verify(&rc.to_jcs(), &keys, None, None);
                assert!(res.ok, "{rid} input receipt: {:?} {}", res.code, res.detail);
                assert_eq!(res.level, Some(Level::Signed));
            }
        }
    }
}

#[test]
fn input_leaf_vector_with_core() {
    let v = vectors();
    let x = by_id(&v, "leaf/input");
    let (inp, exp) = (m(x, "input"), m(x, "expect"));
    let kd = m(inp, "key_document");
    let mut keys = datumesh_core::Keys::new();
    keys.insert_response(ms(kd, "host"), 200, Some(&kd.to_jcs()));
    let rc = m(inp, "receipt").to_jcs();
    assert!(verify(&rc, &keys, None, None).ok);
    let rh = receipt_hash(&rc).unwrap();
    assert_eq!(rh, ms(exp, "receipt_hash"));
    let mut pre = vec![0x03];
    pre.extend_from_slice(&hex(&rh));
    assert_eq!(to_hex(&pre), ms(exp, "preimage"));
    assert_eq!(to_hex(&h(&pre)), ms(exp, "leaf"));
}

#[test]
fn plain_tree_vectors_with_the_support_tree() {
    let v = vectors();
    for n in 1..=9u32 {
        let x = by_id(&v, &format!("tree/plain/{n}"));
        let leaves: Vec<[u8; 32]> = (0..n)
            .map(|k| {
                let mut b = vec![0x00, (k % 256) as u8];
                b.extend_from_slice(&k.to_le_bytes());
                h(&b)
            })
            .collect();
        assert_eq!(to_hex(&mth(&leaves)), ms(m(x, "expect"), "root"), "tree/plain/{n}");
    }
}

#[test]
fn hand_json_is_section_11_and_hashes_to_the_vectors() {
    let v = vectors();
    let hand = hand_json();
    assert_eq!(hand.len(), 8, "hand.json holds the 8 preimages of the leaf and node vectors");
    for (k, pre) in &hand {
        let exp = m(by_id(&v, k), "expect");
        assert_eq!(pre, ms(exp, "preimage"), "{k} preimage");
        let want = exp.get("leaf").or_else(|| exp.get("h")).map(s).unwrap();
        assert_eq!(to_hex(&h(&hex(pre))), want, "{k}");
    }
    let blocks = hand_blocks();
    assert_eq!(blocks.len(), 6, "six hand-written blocks in section 11");
    for (k, hx) in &blocks {
        let pre = hand.iter().find(|(id, _)| id == k).map(|(_, p)| p).unwrap_or_else(|| panic!("{k} not in hand.json"));
        assert_eq!(hx, pre, "section 11's block {k} is hand.json's preimage");
    }
}

#[test]
fn must_fail_counts_and_codes_by_kind() {
    let v = vectors();
    let fail: Vec<&Value> =
        v.iter().filter(|x| matches!(m(x, "expect").get("verified"), Some(Value::Bool(false)))).collect();
    assert_eq!(fail.len(), 161);
    for x in &fail {
        assert!(m(x, "expect").get("code").and_then(Value::as_str).is_some_and(|c| c.starts_with("E_")), "{}", id(x));
    }
}
