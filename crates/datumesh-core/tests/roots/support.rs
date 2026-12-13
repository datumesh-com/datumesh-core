//! Shared by the `roots` tests: the copied draft files, JSON helpers, and a small independent
//! Merkle tree (RFC 9162 2.1.1 with the draft's 6.1 difference) used to check the vectors'
//! own structure and to rebuild results for the errata cases. Nothing here calls
//! `datumesh_core::roots`; only the core that exists since 0.4.0.
#![allow(dead_code)]

use datumesh_core::json::{self, Value};
use datumesh_core::{sha256, Keys};

/// The copied draft folder.
pub const DRAFT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/roots/draft-4.1.1");

/// The five copied files and their SHA-256, as the README lists them. `ERRATA-4.1.1-E5-E16.md`
/// is the errata file as extended with E5 to E16; its first part is `ERRATA-4.1.1.md`.
pub const FILES: [(&str, &str); 5] = [
    ("SPEC-result-roots.md", "42b4ebeba291f1b4239686e06a65557ffd661b090a901786fc9e4c14af8eb8ce"),
    ("vectors/vectors.json", "239fd9f5e6eda6d946ebabd468f9a0d522fe193fd446f145ff71bbd2c8e9d874"),
    ("vectors/hand.json", "9b09d757a008df2279d5c73015265e063fc4fd5aa35cd6b9692b31ae77153f96"),
    ("ERRATA-4.1.1.md", "d3372792ffadb02cc5cdc8e31bcd38553a8f75999e0116cd4c3405563d21735c"),
    ("ERRATA-4.1.1-E5-E16.md", "1124f567327398ac2ea07637b8094cc5fa7cb468beddbaffbaa0709d8c398290"),
];

pub fn read(rel: &str) -> Vec<u8> {
    std::fs::read(format!("{DRAFT}/{rel}")).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// `vectors.json`, parsed by core's strict parser (SPEC 6.1).
pub fn vectors() -> Vec<Value> {
    match json::parse(&read("vectors/vectors.json")).expect("vectors.json is strict JSON") {
        Value::Array(v) => v,
        _ => panic!("vectors.json is a list"),
    }
}

/// `hand.json`: vector id to the hex of its hand-written preimage.
pub fn hand_json() -> Vec<(String, String)> {
    let v = json::parse(&read("vectors/hand.json")).expect("hand.json is strict JSON");
    v.as_object().expect("hand.json is an object").iter().map(|(k, x)| (k.clone(), s(x).to_string())).collect()
}

/// Section 11's hand-written blocks, read as `verify_vectors.py` reads them: each fenced block
/// opened by "```hand <id>"; on each line, the hex before '#', spaces removed.
pub fn hand_blocks() -> Vec<(String, String)> {
    let text = String::from_utf8(read("SPEC-result-roots.md")).expect("UTF-8");
    let mut out: Vec<(String, String)> = Vec::new();
    let mut cur: Option<usize> = None;
    for line in text.split_inclusive('\n') {
        if cur.is_none() && line.starts_with("```hand ") {
            out.push((line[8..].trim().to_string(), String::new()));
            cur = Some(out.len() - 1);
        } else if cur.is_some() && line.starts_with("```") {
            cur = None;
        } else if let Some(i) = cur {
            let before = line.split('#').next().unwrap_or("");
            out[i].1.push_str(&before.trim().replace(' ', ""));
        }
    }
    out
}

pub fn by_id<'a>(v: &'a [Value], id: &str) -> &'a Value {
    v.iter().find(|x| x.get("id").and_then(Value::as_str) == Some(id)).unwrap_or_else(|| panic!("no vector {id}"))
}

pub fn id(v: &Value) -> &str {
    s(v.get("id").expect("id"))
}

pub fn s(v: &Value) -> &str {
    v.as_str().unwrap_or_else(|| panic!("not a string: {v:?}"))
}

pub fn m<'a>(v: &'a Value, name: &str) -> &'a Value {
    v.get(name).unwrap_or_else(|| panic!("no member {name}"))
}

pub fn ms<'a>(v: &'a Value, name: &str) -> &'a str {
    s(m(v, name))
}

pub fn arr(v: &Value) -> &[Value] {
    match v {
        Value::Array(a) => a,
        _ => panic!("not an array: {v:?}"),
    }
}

/// A JSON number or a decimal string, as an integer.
pub fn int(v: &Value) -> u64 {
    match v {
        Value::String(t) => t.parse().unwrap(),
        _ => v.as_number_text().expect("a number").parse().unwrap(),
    }
}

pub fn string(t: &str) -> Value {
    Value::String(t.to_string())
}

pub fn object(members: Vec<(&str, Value)>) -> Value {
    Value::Object(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// `v` with member `name` replaced (or appended when absent).
pub fn with(v: &Value, name: &str, new: Value) -> Value {
    let mut ms = v.as_object().expect("an object").to_vec();
    match ms.iter_mut().find(|(k, _)| k == name) {
        Some(slot) => slot.1 = new,
        None => ms.push((name.to_string(), new)),
    }
    Value::Object(ms)
}

/// `v` without the members named.
pub fn without(v: &Value, names: &[&str]) -> Value {
    Value::Object(
        v.as_object().expect("an object").iter().filter(|(k, _)| !names.contains(&k.as_str())).cloned().collect(),
    )
}

pub fn hex(t: &str) -> Vec<u8> {
    assert!(t.len().is_multiple_of(2), "odd hex");
    (0..t.len()).step_by(2).map(|i| u8::from_str_radix(&t[i..i + 2], 16).expect("hex")).collect()
}

pub fn hex32(t: &str) -> [u8; 32] {
    hex(t).try_into().expect("32 bytes")
}

pub fn to_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn h(b: &[u8]) -> [u8; 32] {
    sha256(b)
}

/// The draft's MTH (6.1): leaves are already hashes, so MTH({d0}) = d0.
pub fn mth(leaves: &[[u8; 32]]) -> [u8; 32] {
    assert!(!leaves.is_empty(), "no tree is empty");
    if leaves.len() == 1 {
        return leaves[0];
    }
    let k = split(leaves.len());
    node(&mth(&leaves[..k]), &mth(&leaves[k..]))
}

pub fn node(l: &[u8; 32], r: &[u8; 32]) -> [u8; 32] {
    let mut b = vec![0x01];
    b.extend_from_slice(l);
    b.extend_from_slice(r);
    h(&b)
}

/// The largest power of two less than n (n > 1).
fn split(n: usize) -> usize {
    let mut k = 1;
    while k * 2 < n {
        k *= 2;
    }
    k
}

/// RFC 9162 2.1.3.1's inclusion proof of leaf `i`, siblings from the bottom up.
pub fn proof(leaves: &[[u8; 32]], i: usize) -> Vec<[u8; 32]> {
    if leaves.len() <= 1 {
        return Vec::new();
    }
    let k = split(leaves.len());
    if i < k {
        let mut p = proof(&leaves[..k], i);
        p.push(mth(&leaves[k..]));
        p
    } else {
        let mut p = proof(&leaves[k..], i - k);
        p.push(mth(&leaves[..k]));
        p
    }
}

/// A function entry's hash (5.4): SHA-256(0x06 ‖ JCS(entry)).
pub fn entry_hash(e: &Value) -> [u8; 32] {
    let mut b = vec![0x06];
    b.extend_from_slice(&e.to_jcs());
    h(&b)
}

/// The root object's id (8.1): SHA-256 of the JCS of the object without `sig` and `time`.
pub fn object_body(o: &Value) -> Vec<u8> {
    without(o, &["sig", "time"]).to_jcs()
}

/// Key documents given as the vectors give them, `{host: document}`, as core's `Keys`.
pub fn keys_from(docs: &Value) -> Keys {
    let mut keys = Keys::new();
    for (host, doc) in docs.as_object().expect("key_documents is an object") {
        keys.insert_response(host, 200, Some(&doc.to_jcs()));
    }
    keys
}
