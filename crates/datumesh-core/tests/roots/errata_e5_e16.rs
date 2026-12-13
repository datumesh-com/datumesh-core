//! The cases of `roots_errata.rs` for errata E5 to E16 (`ERRATA-4.1.1-E5-E16.md`), which the
//! verifier follows from the planner's ruling 2026-12-13-02. Each test names its entry. No
//! vector covers these yet: the inputs are built here, from `result/example` and the rebuild of
//! `errata.rs`, and `roots_vectors.rs` holds the ignored tests that wait for the next draft's
//! vectors.
//!
//! Entries with no test of their own here: E5 corrects only the draft's count (the counts stay
//! pinned in `roots_vectors.rs`); E7's tampered receipt is the vector
//! `result/bad-input-receipt-tampered`, whose code the runner overrides; E8 is what the harness
//! and `sign_object` already check (the signature and the id are over the JCS `payload`), and its
//! vectors wait (a `sig` over the id's hex cannot be made with the public API); E9's arithmetic is
//! in `roots_limits.rs`; E15 is `errata.rs`'s `e1_what_a_read_must_still_name`.

use datumesh_core::json::Value;
use datumesh_core::roots::{self, CellDraw, Drawn, Held, RootResult};
use datumesh_core::{receipt_hash, Keys, SigningKey};

use super::errata::*;
use super::support::*;

const NONCE: [u8; 32] = [0x5a; 32];

/// The code and the cause of a refusal (E7).
fn code_cause<T: core::fmt::Debug>(r: RootResult<T>) -> (String, Option<&'static str>) {
    match r {
        Ok(v) => (format!("not refused: {v:?}"), None),
        Err(e) => (e.code_str().to_string(), e.cause_str()),
    }
}

/// The example's receipt of `function` at `index`, as the vector gives it.
fn vector_receipt(r: &Rebuilt, function: &str, index: u64) -> Value {
    r.receipts
        .iter()
        .find(|x| ms(x, "function") == function && int(m(x, "index")) == index)
        .unwrap_or_else(|| panic!("no receipt {function} {index}"))
        .clone()
}

fn verify_with(r: &Rebuilt, keys: &Keys, receipt: &Value) -> RootResult<String> {
    roots::verify_receipt(&Held::new(&r.object, &r.job, keys).with_dictionaries(&r.dictionaries), receipt)
}

/// `receipt` with its `part_path[k]` member `name` set to `value`.
fn with_path_node(receipt: &Value, k: usize, name: &str, value: &str) -> Value {
    let mut path = arr(m(receipt, "part_path")).to_vec();
    path[k] = with(&path[k], name, string(value));
    with(receipt, "part_path", Value::Array(path))
}

fn with_part_sums(receipt: &Value, name: &str, value: &str) -> Value {
    with(receipt, "part_sums", with(m(receipt, "part_sums"), name, string(value)))
}

fn hexes(p: &[[u8; 32]]) -> Value {
    Value::Array(p.iter().map(|x| string(&to_hex(x))).collect())
}

// ------------------------------------------------------------------ E6 (8.4)

const BANK: &str = "bank.example";
const VAR: &str = "bank.example/var";
const BANK_JOB: [(&str, &str); 2] = [("data.example.org/face", "input"), (VAR, "computed")];

/// E6: the declarations that count are those in the key document of the host of the last
/// function's namespace (`bank.example` for `bank.example/var`), as SPEC 10.3 reads them.
#[test]
fn e6_the_namespace_hosts_declarations_count() {
    let keys = checked_keys(&[
        (BANK, key_document(BANK, Some(&declared(VAR, None)))),
        (FIRST_PARTY, key_document(FIRST_PARTY, None)),
    ]);
    let got = roots::result_licence(&job(&BANK_JOB), &[RESTRICTED], &keys, ISSUED, "CC0-1.0");
    assert_eq!(got.unwrap(), RESTRICTED);
}

/// E6: not the first party's declarations, nor the restricted input's publisher's. Each of
/// those documents declares the restricted licence for a function of its own host (the only
/// kind a key document may declare, SPEC 9.2); the namespace host's document declares nothing,
/// so the result has no licence.
#[test]
fn e6_not_the_first_partys_nor_the_inputs_publishers() {
    let keys = checked_keys(&[
        (BANK, key_document(BANK, None)),
        (FIRST_PARTY, key_document(FIRST_PARTY, Some(&declared("results.example.org/var", None)))),
        ("data.example.org", key_document("data.example.org", Some(&declared("data.example.org/var", None)))),
    ]);
    let got = roots::result_licence(&job(&BANK_JOB), &[RESTRICTED], &keys, ISSUED, "CC0-1.0");
    assert_eq!(code(got), "E_ROOT_LICENCE");
}

/// E6: a verifier that cannot obtain the namespace host's document cannot recompute a licence
/// that depends on it: `E_KEY_UNAVAILABLE` (none held, or not retrieved), `E_KEY_DOC` (malformed).
#[test]
fn e6_no_document_for_the_namespace_host() {
    let job = job(&BANK_JOB);
    let lic = [RESTRICTED];
    let none = checked_keys(&[(FIRST_PARTY, key_document(FIRST_PARTY, None))]);
    assert_eq!(code(roots::result_licence(&job, &lic, &none, ISSUED, "CC0-1.0")), "E_KEY_UNAVAILABLE", "none held");
    let mut gone = Keys::new();
    gone.insert_unavailable(BANK);
    assert_eq!(code(roots::result_licence(&job, &lic, &gone, ISSUED, "CC0-1.0")), "E_KEY_UNAVAILABLE", "not retrieved");
    let mut status = Keys::new();
    status.insert_response(BANK, 404, None);
    assert_eq!(code(roots::result_licence(&job, &lic, &status, ISSUED, "CC0-1.0")), "E_KEY_UNAVAILABLE", "HTTP 404");
    let mut bad = Keys::new();
    bad.insert_response(BANK, 200, Some(b"{}"));
    assert_eq!(code(roots::result_licence(&job, &lic, &bad, ISSUED, "CC0-1.0")), "E_KEY_DOC", "malformed");
}

/// E6 with E2: the document matters only for one restricted input, when the declarations decide.
/// With open inputs, none, or a conflict, the licence does not depend on it, and a verifier
/// without it gives the same answer as with it.
#[test]
fn e6_the_document_is_needed_only_when_the_declarations_decide() {
    let job = job(&BANK_JOB);
    let none = Keys::new();
    let got = |lic: &[&str]| roots::result_licence(&job, lic, &none, ISSUED, "CC0-1.0");
    assert_eq!(got(&["CC0-1.0", "CC-BY-4.0"]).unwrap(), "CC-BY-4.0", "open inputs");
    assert_eq!(got(&[]).unwrap(), "CC0-1.0", "no inputs: the first party's own");
    assert_eq!(code(got(&[RESTRICTED, "https://other.example/terms"])), "E_ROOT_LICENCE", "two restricted");
    assert_eq!(code(got(&[RESTRICTED, "CC-BY-SA-4.0"])), "E_ROOT_LICENCE", "share-alike with restricted");
}

// ------------------------------------------------------------------ E7 and E11 (9.1 step 7, 8.2 step 2)

const PUBLISHER: &str = "data.example.org";

/// E7 with E11: the publisher's key document missing. The input receipt fails SPEC 10.1 with
/// `E_KEY_UNAVAILABLE`, reported as `E_ROOT_INPUT` with that cause (vector
/// `result/bad-input-key-document-missing` of the next draft). A malformed document gives the
/// cause `E_KEY_DOC`, one without the receipt's key `E_KEY_UNKNOWN`. A computed cell of the
/// same result, which needs no publisher, still verifies.
#[test]
fn e7_an_input_receipt_that_fails_is_e_root_input_with_spec_s_code() {
    let r = example();
    let face = vector_receipt(&r, "local.invalid/face", 0);
    let value = vector_receipt(&r, "local.invalid/value", 0);
    let id = r.id();
    let first = || {
        let mut k = Keys::new();
        k.insert_response(FIRST_PARTY, 200, Some(&m(&r.docs, FIRST_PARTY).to_jcs()));
        k
    };

    let all = r.keys();
    assert_eq!(verify_with(&r, &all, &face).unwrap(), id, "control: the example as given");

    let missing = first();
    assert_eq!(code_cause(verify_with(&r, &missing, &face)), ("E_ROOT_INPUT".into(), Some("E_KEY_UNAVAILABLE")));
    assert_eq!(verify_with(&r, &missing, &value).unwrap(), id, "a computed cell");

    let mut malformed = first();
    malformed.insert_response(PUBLISHER, 200, Some(b"{}"));
    assert_eq!(code_cause(verify_with(&r, &malformed, &face)), ("E_ROOT_INPUT".into(), Some("E_KEY_DOC")));

    let mut other_key = first();
    other_key.insert_response(PUBLISHER, 200, Some(&key_document(PUBLISHER, None).to_jcs()));
    assert_eq!(code_cause(verify_with(&r, &other_key, &face)), ("E_ROOT_INPUT".into(), Some("E_KEY_UNKNOWN")));
}

/// The publisher's key that signs the rebuilt input receipts, added to its key document beside
/// its own key (so the other input receipts keep their signatures).
fn publisher_key() -> SigningKey {
    SigningKey::from_seed(&[0x6d; 32])
}

/// `r` with the receipt of the plain input `function` at `index` changed by `change`, signed
/// again by `publisher_key()`, its part and top leaf rebuilt (4, 6.1, 6.3), and the result
/// sealed. Returns the new cell receipt, with its paths.
fn resign_input(r: &mut Rebuilt, function: &str, index: u64, change: impl Fn(&Value) -> Value) -> Value {
    let pk = publisher_key();
    let doc = m(&r.docs, PUBLISHER).clone();
    let mut ks = arr(m(&doc, "keys")).to_vec();
    if !ks.iter().any(|k| ms(k, "id") == pk.key_id()) {
        ks.push(object(vec![
            ("alg", string("ed25519")),
            ("id", string(pk.key_id())),
            ("public", string(&to_hex(&pk.public_key()))),
            ("valid_from", string("2020-01-01T00:00:00.000000Z")),
        ]));
    }
    r.docs = with(&r.docs, PUBLISHER, with(&doc, "keys", Value::Array(ks)));

    let at = r
        .receipts
        .iter()
        .position(|x| ms(x, "function") == function && int(m(x, "index")) == index)
        .unwrap_or_else(|| panic!("no receipt {function} {index}"));
    let unsigned = without(&change(m(&r.receipts[at], "receipt")), &["sig"]);
    let unsigned = with(&unsigned, "computed_by", string(&format!("{PUBLISHER}#{}", pk.key_id())));
    let sig = roots::sign_object(&unsigned, &pk).unwrap_or_else(|e| panic!("sign_object: {e}"));
    let signed = with(&unsigned, "sig", string(&sig));
    r.receipts[at] = with(&r.receipts[at], "receipt", signed);

    let entry = m(&r.receipts[at], "entry").clone();
    assert_eq!(ms(&entry, "tree"), "plain", "a plain input");
    let p = r.part_size();
    let part = index / p;
    let mut cells: Vec<&Value> =
        r.receipts.iter().filter(|x| ms(x, "function") == function && int(m(x, "index")) / p == part).collect();
    cells.sort_by_key(|x| int(m(x, "index")));
    let leaves: Vec<[u8; 32]> = cells
        .iter()
        .map(|x| {
            // 4: SHA-256 over the JCS of the receipt without `sig`. Hashed here, since core's
            // `receipt_hash` refuses a receipt out of time order; for every receipt core takes,
            // the two agree.
            let rc = m(x, "receipt");
            let rh = h(&without(rc, &["sig"]).to_jcs());
            if let Ok(core) = receipt_hash(&rc.to_jcs()) {
                assert_eq!(to_hex(&rh), core, "the receipt hash");
            }
            let mut b = vec![0x03];
            b.extend_from_slice(&rh);
            h(&b)
        })
        .collect();
    let mut top = vec![0x05];
    top.extend_from_slice(&entry_hash(&entry));
    top.extend_from_slice(&(part as u32).to_le_bytes());
    top.extend_from_slice(&mth(&leaves));
    r.tops[(int(m(&entry, "base")) + part) as usize] = h(&top);
    // Every receipt of the part gets its path in the new part tree.
    for x in r.receipts.iter_mut() {
        if ms(x, "function") == function && int(m(x, "index")) / p == part {
            let offset = (int(m(x, "index")) - part * p) as usize;
            *x = with(x, "part_path", hexes(&proof(&leaves, offset)));
        }
    }
    r.seal();
    r.receipt(function, index)
}

/// E7: an input receipt whose own time order fails SPEC 10.1 (its `asof` after its `issued`)
/// is `E_ROOT_INPUT` with the cause `E_TIME_ORDER` (vector `result/bad-input-receipt-time-order`
/// of the next draft). The control, signed again with nothing else changed, verifies, so the
/// refusal is the rule's. The receipt stays within M5 and N6: its `issued` is before the
/// result's, its `asof` the result's.
#[test]
fn e7_an_input_receipt_out_of_time_order() {
    let mut r = example();
    let control = resign_input(&mut r, "local.invalid/hold", 0, |x| x.clone());
    assert_eq!(r.verify(&control).unwrap(), r.id(), "control: signed again, unchanged");
    assert_eq!(r.verify(&r.receipt("local.invalid/hold", 1)).unwrap(), r.id(), "control: its neighbour");

    let mut r = example();
    let early =
        resign_input(&mut r, "local.invalid/hold", 0, |x| with(x, "issued", string("2026-12-03T00:00:00.000000Z")));
    assert_eq!(ms(m(&early, "receipt"), "asof"), "2026-12-04T00:00:00.000000Z");
    assert_eq!(code_cause(r.verify(&early)), ("E_ROOT_INPUT".into(), Some("E_TIME_ORDER")));
}

/// E7: the cause is the input's alone. A refusal of the root object itself, or of a check of
/// step 7 that is the root's own (M1, N6), carries no cause.
#[test]
fn e7_no_cause_outside_an_input_receipt() {
    let mut r = example();
    r.set_asof("2026-12-03T00:00:00.000000Z");
    r.seal();
    let face = r.receipt("local.invalid/face", 0);
    assert_eq!(code_cause(r.verify(&face)), ("E_ROOT_INPUT".into(), None), "N6: the receipt's asof after the result's");
    let all = vectors();
    let inp = m(by_id(&all, "object/bad-signature"), "input");
    let keys = keys_from(m(inp, "key_documents"));
    let got = roots::check_object(m(inp, "object"), &keys);
    assert_eq!(code_cause(got), ("E_SIGNATURE".into(), None), "the root's own signature");
}

// ------------------------------------------------------------------ E9 (5.7, 6.2, 3.1)

fn ten(k: usize) -> String {
    format!("1{}", "0".repeat(k))
}

/// E9: an entry's `sum` or `abs_sum` past 300 characters breaks its form: `E_ROOT_MANIFEST`,
/// not `E_ROOT_SUM` (vector `object/bad-sum-too-long` of the next draft). 300 characters is the
/// form.
#[test]
fn e9_an_entry_sum_past_300_characters() {
    let r = example();
    let e =
        r.entries.iter().find(|e| e.get("function").and_then(Value::as_str) == Some("local.invalid/value")).unwrap();
    assert!(roots::check_entry(e, 2).is_ok(), "control");
    let at300 = with(&with(e, "sum", string(&ten(299))), "abs_sum", string(&ten(299)));
    assert!(roots::check_entry(&at300, 2).is_ok(), "300 characters");
    // Each case keeps |sum| <= abs_sum, so only the length can refuse it.
    let sum = with(&with(e, "sum", string(&ten(300))), "abs_sum", string(&ten(300)));
    assert_eq!(code(roots::check_entry(&sum, 2)), "E_ROOT_MANIFEST", "sum and abs_sum");
    assert_eq!(code(roots::check_entry(&with(e, "abs_sum", string(&ten(300))), 2)), "E_ROOT_MANIFEST", "abs_sum");
}

/// E9: a path node's or a top leaf's `S` or `A` past 300 characters breaks the receipt's form:
/// `E_ROOT_PATH`, checked before any arithmetic, so never `E_ROOT_SUM` (vector
/// `result/bad-path-S-too-long` of the next draft). The node keeps `A >= |S|`.
#[test]
fn e9_a_stated_path_sum_past_300_characters() {
    let r = example();
    let x = r.receipt("local.invalid/value", 0);
    assert_eq!(r.verify(&x).unwrap(), r.id(), "control");
    let long = ten(300);
    let node = with_path_node(&with_path_node(&x, 0, "S", &long), 0, "A", &long);
    assert_eq!(code(r.verify(&node)), "E_ROOT_PATH", "a path node");
    let sums = with_part_sums(&with_part_sums(&x, "S", &long), "A", &long);
    assert_eq!(code(r.verify(&sums)), "E_ROOT_PATH", "part_sums");
}

/// E9: the same in 9.3 step 0: a part's stated `S` and `A` past 300 characters is `E_ROOT_PATH`.
#[test]
fn e9_a_stated_part_sum_past_300_characters_in_step_0() {
    let all = vectors();
    let inp = m(by_id(&all, "audit/sums"), "input");
    let keys = keys_from(m(inp, "key_documents"));
    let held = Held::new(m(inp, "object"), m(inp, "job"), &keys);
    let f = m(inp, "function");
    assert!(roots::check_sums(&held, f).is_ok(), "control");
    let mut parts = arr(m(f, "parts")).to_vec();
    parts[0] = with(&with(&parts[0], "S", string(&ten(300))), "A", string(&ten(300)));
    assert_eq!(code(roots::check_sums(&held, &with(f, "parts", Value::Array(parts)))), "E_ROOT_PATH");
}

// ------------------------------------------------------------------ E10 (8.2 step 5)

/// E10: the interim rule refuses every key with `valid_to`, one in 2099 too (vector
/// `object/bad-revoked-far-future` of the next draft).
#[test]
fn e10_a_far_future_valid_to_is_e_root_time() {
    let mut r = example();
    r.seal();
    let doc = m(&r.docs, FIRST_PARTY).clone();
    let k = with(&arr(m(&doc, "keys"))[0], "valid_to", string("2099-01-01T00:00:00.000000Z"));
    r.docs = with(&r.docs, FIRST_PARTY, with(&doc, "keys", Value::Array(vec![k])));
    let keys = r.keys();
    keys.get_document(FIRST_PARTY).expect("a valid key document");
    assert_eq!(code(roots::check_object(&r.object, &keys)), "E_ROOT_TIME");
    assert_eq!(code(r.verify(&r.receipt("local.invalid/value", 0))), "E_ROOT_TIME");
}

// ------------------------------------------------------------------ E11 (8.2 step 2)

/// E11: no key document for the host `computed_by` names is SPEC 9.3's `E_KEY_UNAVAILABLE`, a
/// malformed one `E_KEY_DOC`, and a document without the key `E_KEY_UNKNOWN` (vector
/// `object/bad-key-document-missing` of the next draft).
#[test]
fn e11_the_first_partys_key_document() {
    let r = example();
    let x = r.receipt("local.invalid/value", 0);
    let publisher = || keys_from(&without(&r.docs, &[FIRST_PARTY]));
    let cases: Vec<(&str, Keys, &str)> = vec![
        ("none held", publisher(), "E_KEY_UNAVAILABLE"),
        (
            "not retrieved",
            {
                let mut k = publisher();
                k.insert_unavailable(FIRST_PARTY);
                k
            },
            "E_KEY_UNAVAILABLE",
        ),
        (
            "HTTP 404",
            {
                let mut k = publisher();
                k.insert_response(FIRST_PARTY, 404, None);
                k
            },
            "E_KEY_UNAVAILABLE",
        ),
        (
            "malformed",
            {
                let mut k = publisher();
                k.insert_response(FIRST_PARTY, 200, Some(b"{}"));
                k
            },
            "E_KEY_DOC",
        ),
        (
            "another key",
            {
                let mut k = publisher();
                k.insert_response(FIRST_PARTY, 200, Some(&key_document(FIRST_PARTY, None).to_jcs()));
                k
            },
            "E_KEY_UNKNOWN",
        ),
    ];
    for (what, keys, want) in &cases {
        assert_eq!(code(roots::check_object(&r.object, keys)), *want, "check_object: {what}");
        assert_eq!(code(verify_with(&r, keys, &x)), *want, "verify_receipt: {what}");
    }
}

// ------------------------------------------------------------------ a function of zeros (E12, E16)

const Z: &str = "local.invalid/z";

/// num(0), 3.1: `0x08 ‖ 0 as i64le` (vector `value/number/0`).
fn num0() -> Vec<u8> {
    let mut b = vec![0x08];
    b.extend_from_slice(&[0; 8]);
    b
}

/// The leaf of `z(i: integer c) = number 0` (4), written from the bytes of `leaf/cell-wide`'s
/// form and the `value/integer`, `value/number` vectors.
fn z_leaf(c: u8) -> [u8; 32] {
    let mut b = vec![0x00];
    b.extend_from_slice(&(Z.len() as u16).to_le_bytes());
    b.extend_from_slice(Z.as_bytes());
    b.extend_from_slice(&[0x01, 0x01, b'i', 0x09, c, 0, 0, 0, 0, 0, 0, 0]);
    b.extend_from_slice(&num0());
    h(&b)
}

/// A sum node of two triples whose S and A are 0 (6.2).
fn zero_node(l: &[u8; 32], r: &[u8; 32]) -> [u8; 32] {
    let mut b = vec![0x02];
    for x in [l, r] {
        b.extend_from_slice(x);
        b.extend_from_slice(&num0());
        b.extend_from_slice(&num0());
    }
    h(&b)
}

fn z_entry(base: u64) -> Value {
    object(vec![
        ("abs_sum", string("0")),
        ("base", string(&base.to_string())),
        ("fn_hash", string(&"7".repeat(64))),
        ("function", string(Z)),
        (
            "groups",
            Value::Array(vec![object(vec![
                ("keys", Value::Array(vec![string("i")])),
                ("regular", object(vec![("hi", string("1")), ("lo", string("0")), ("step", string("1"))])),
                ("type", string("integer")),
            ])]),
        ),
        ("parts", string("1")),
        ("role", string("computed")),
        ("size", string("2")),
        ("sum", string("0")),
        ("tree", string("sum")),
        ("type", string("number")),
    ])
}

/// The example with `z(i)`, i in 0..1, every value 0, added as its last function: one sum part
/// of two leaves, so each cell's path has one node, `(leaf, 0, 0)`.
fn with_zeros() -> Rebuilt {
    let mut r = example();
    let nf = r.functions();
    let base: u64 = r.entries[..nf].iter().map(|e| int(m(e, "parts"))).sum();
    let mut fs = arr(m(&r.job, "functions")).to_vec();
    fs.push(object(vec![("fn_hash", string(&"7".repeat(64))), ("name", string(Z)), ("role", string("computed"))]));
    r.job = with(&r.job, "functions", Value::Array(fs));
    let entry = z_entry(base);
    r.entries.insert(nf, entry.clone());
    let root = zero_node(&z_leaf(0), &z_leaf(1));
    let mut top = vec![0x05];
    top.extend_from_slice(&entry_hash(&entry));
    top.extend_from_slice(&0u32.to_le_bytes());
    top.extend_from_slice(&root);
    top.extend_from_slice(&num0());
    top.extend_from_slice(&num0());
    r.tops.push(h(&top));
    r.seal();
    r
}

fn z_receipt(r: &Rebuilt, c: u8) -> Value {
    let nf = r.functions();
    let hashes: Vec<[u8; 32]> = r.entries.iter().map(entry_hash).collect();
    let zero_sums = || object(vec![("A", string("0")), ("S", string("0"))]);
    let sibling = object(vec![("A", string("0")), ("S", string("0")), ("h", string(&to_hex(&z_leaf(1 - c))))]);
    object(vec![
        ("function", string(Z)),
        (
            "args",
            Value::Array(vec![object(vec![
                ("name", string("i")),
                ("type", string("integer")),
                ("value", string(&c.to_string())),
            ])]),
        ),
        ("type", string("number")),
        ("value", string("0")),
        ("entry", r.entries[nf - 1].clone()),
        ("entry_index", string(&(nf - 1).to_string())),
        ("manifest_path", hexes(&proof(&hashes, nf - 1))),
        ("index", string(&c.to_string())),
        ("part", string("0")),
        ("part_path", Value::Array(vec![sibling])),
        ("part_sums", zero_sums()),
        ("top_path", hexes(&proof(&r.tops, r.tops.len() - 1))),
    ])
}

/// 9.3 step 0's input for `z`: its entry, and its one part's top-leaf fields with the top path.
fn z_sums(r: &Rebuilt, s: &str, a: &str) -> Value {
    let nf = r.functions();
    let hashes: Vec<[u8; 32]> = r.entries.iter().map(entry_hash).collect();
    let root = zero_node(&z_leaf(0), &z_leaf(1));
    object(vec![
        ("entry", r.entries[nf - 1].clone()),
        ("entry_index", string(&(nf - 1).to_string())),
        ("manifest_path", hexes(&proof(&hashes, nf - 1))),
        (
            "parts",
            Value::Array(vec![object(vec![
                ("h", string(&to_hex(&root))),
                ("S", string(s)),
                ("A", string(a)),
                ("top_path", hexes(&proof(&r.tops, r.tops.len() - 1))),
            ])]),
        ),
    ])
}

/// The control for E12 and E16: the function of zeros is a valid function. Its cells verify,
/// the whole manifest does, and 9.3 step 0 passes with `A = 0`.
#[test]
fn zeros_control_a_function_of_zeros_verifies() {
    let r = with_zeros();
    let id = r.id();
    assert_eq!(r.manifest().unwrap(), id);
    for c in 0..2 {
        assert_eq!(r.verify(&z_receipt(&r, c)).unwrap(), id, "z({c})");
    }
    assert_eq!(r.verify(&r.receipt("local.invalid/value", 13)).unwrap(), id);
    let keys = r.keys();
    let held = Held::new(&r.object, &r.job, &keys);
    roots::check_sums(&held, &z_sums(&r, "0", "0")).unwrap();
}

// ------------------------------------------------------------------ E12 (9.3, 9.4)

/// E12: when `A_f` is 0 there is no value draw. The auditor draws by cell (9.2) instead, with
/// the same `n` and 9.2's labels, and the result says so (vector `audit/draw-by-value-all-zero`
/// of the next draft). With `n >= size_f` that is no draw at all (E14).
#[test]
fn e12_a_value_draw_over_zeros_is_a_draw_by_cell() {
    let r = with_zeros();
    let id = hex32(&r.id());
    let cells = [(0u64, "0"), (1, "0")];
    let by_cell = roots::draw_by_cell(&NONCE, &id, Z, 2, 1);
    assert!(by_cell.is_some(), "n = 1 below size 2");
    assert_eq!(roots::draw_by_value(&NONCE, &id, Z, &cells, 1).unwrap(), Drawn::ByCell(by_cell));
    assert_eq!(roots::draw_by_value(&NONCE, &id, Z, &cells, 2).unwrap(), Drawn::ByCell(None), "n = size_f");
}

/// E12: the same for 9.4 when the size column's `A` is 0: the function is drawn by cell, under
/// its own name, over its `size`.
#[test]
fn e12_a_size_draw_over_zeros_is_a_draw_by_cell() {
    let all = vectors();
    let x = by_id(&all, "audit/draw-by-size");
    let inp = m(x, "input");
    let (fe, se) = (m(m(inp, "function"), "entry"), m(m(inp, "size_column"), "entry"));
    let (oid, n) = (hex32(ms(inp, "object_id")), int(m(inp, "n")));
    let kind = ms(fe, "function");
    let size_f = int(m(fe, "size"));
    assert!(n < size_f);
    let zeros: Vec<(u64, &str)> = (0..int(m(se, "size"))).map(|i| (i, "0")).collect();
    let got = roots::draw_by_size(&NONCE, &oid, fe, se, &zeros, n).unwrap();
    assert_eq!(got, Drawn::ByCell(roots::draw_by_cell(&NONCE, &oid, kind, size_f, n)));
    assert!(matches!(got, Drawn::ByCell(Some(_))));
}

// ------------------------------------------------------------------ E13 (9.3)

/// `u(label)` of 9.2, as 4 big-endian 64-bit limbs.
fn u(nonce: &[u8; 32], id: &[u8; 32], label: &str) -> [u64; 4] {
    let mut b = nonce.to_vec();
    b.extend_from_slice(id);
    b.extend_from_slice(label.as_bytes());
    let d = h(&b);
    core::array::from_fn(|i| u64::from_be_bytes(d[8 * i..8 * i + 8].try_into().unwrap()))
}

/// ⌊u · a / 2^256⌋ for an integer `a`, exactly.
fn scaled(u: [u64; 4], a: u64) -> u64 {
    let mut carry = 0u128;
    for limb in u.iter().rev() {
        carry = (u128::from(*limb) * u128::from(a) + carry) >> 64;
    }
    carry as u64
}

/// E13's definition, written independently: the drawn cell for `t` is the first cell `c`, in
/// index order, with `x < Σ_{i ≤ c} |v_i|`. With integer values, `x < T` exactly when
/// `⌊u · A / 2^256⌋ < T`.
fn by_running_total(nonce: &[u8; 32], id: &[u8; 32], f: &str, cells: &[(u64, i64)], n: u64) -> Vec<u64> {
    let a: u64 = cells.iter().map(|c| c.1.unsigned_abs()).sum();
    (0..n)
        .map(|t| {
            let x = scaled(u(nonce, id, &format!("{f}#value#{t}")), a);
            let mut total = 0u64;
            cells
                .iter()
                .find(|c| {
                    total += c.1.unsigned_abs();
                    x < total
                })
                .expect("x < A")
                .0
        })
        .collect()
}

/// E13: the draw by value is the first cell whose running total of `|v|` passes `x`. Cells of
/// value 0, between and at the ends, are never drawn, and a negative value counts by its
/// magnitude (vector `audit/draw-by-value-zeros-between` of the next draft). The expected
/// indices are computed here, independently.
#[test]
fn e13_the_draw_by_value_skips_zero_cells() {
    let r = example();
    let id = hex32(&r.id());
    let f = "local.invalid/value";
    let ints: [(u64, i64); 8] = [(0, 0), (1, 5), (2, 0), (3, 0), (4, -3), (5, 0), (6, 7), (7, 0)];
    let texts: Vec<String> = ints.iter().map(|c| c.1.to_string()).collect();
    let cells: Vec<(u64, &str)> = ints.iter().zip(&texts).map(|(c, t)| (c.0, t.as_str())).collect();
    let want = by_running_total(&NONCE, &id, f, &ints, 40);
    assert!(want.iter().all(|i| [1, 4, 6].contains(i)), "no zero cell is drawn: {want:?}");
    for i in [1, 4, 6] {
        assert!(want.contains(&i), "every nonzero cell is reached in 40 draws: {want:?}");
    }
    assert_eq!(roots::draw_by_value(&NONCE, &id, f, &cells, 40).unwrap(), Drawn::Weighted(want));
}

/// E13 against the vector: the independent running total gives `audit/draw-by-value`'s indices
/// (its values are scaled by 1000 to integers, which leaves every share as it was).
#[test]
fn e13_the_running_total_gives_the_vectors_draw() {
    let all = vectors();
    let x = by_id(&all, "audit/draw-by-value");
    let inp = m(x, "input");
    let (oid, kind, n) = (hex32(ms(inp, "object_id")), ms(inp, "kind"), int(m(inp, "n")));
    let ex = by_id(&all, "result/example");
    let mut cells: Vec<(u64, i64)> = arr(m(m(ex, "expect"), "receipts"))
        .iter()
        .filter(|r| ms(r, "function") == kind)
        .map(|r| {
            let v = ms(r, "value");
            let (w, f) = v.split_once('.').unwrap_or((v, ""));
            let f = format!("{f:0<3}");
            assert!(f.len() == 3, "{v}: at most 3 decimals");
            (int(m(r, "index")), format!("{w}{f}").parse::<i64>().unwrap())
        })
        .collect();
    cells.sort();
    let want: Vec<u64> = arr(m(m(x, "expect"), "indices")).iter().map(int).collect();
    assert_eq!(by_running_total(&NONCE, &oid, kind, &cells, n), want);
}

// ------------------------------------------------------------------ E14 (9.2)

/// 9.2 written independently: `x_t = u(f ‖ "#" ‖ t) mod size`, duplicates skipped, until `n`
/// distinct indices or `50n` tries; `tries` is the number of labels used.
fn by_cell(nonce: &[u8; 32], id: &[u8; 32], f: &str, size: u64, n: u64) -> CellDraw {
    let (mut indices, mut tries) = (Vec::new(), 0u64);
    while (indices.len() as u64) < n && tries < 50 * n {
        let x = u(nonce, id, &format!("{f}#{tries}"))
            .iter()
            .fold(0u128, |r, l| ((r << 64) | u128::from(*l)) % u128::from(size));
        tries += 1;
        if !indices.contains(&(x as u64)) {
            indices.push(x as u64);
        }
    }
    CellDraw { indices, tries }
}

/// E14: a draw by cell states its indices and `tries`, both recomputed; `n` must be below
/// `size_f`, and `n >= size_f` is no draw: the auditor checks every cell (vector
/// `audit/draw-by-cell-n-equals-size` of the next draft).
#[test]
fn e14_tries_and_the_size_bound() {
    let r = example();
    let id = hex32(&r.id());
    let f = "local.invalid/value";
    for n in 1..18 {
        let got = roots::draw_by_cell(&NONCE, &id, f, 18, n).unwrap_or_else(|| panic!("n = {n}"));
        assert_eq!(got, by_cell(&NONCE, &id, f, 18, n), "n = {n}");
        assert_eq!(got.indices.len() as u64, n);
    }
    for n in [18, 19, 1000] {
        assert_eq!(roots::draw_by_cell(&NONCE, &id, f, 18, n), None, "n = {n} >= size 18");
    }
    assert_eq!(roots::draw_by_cell(&NONCE, &id, f, 0, 1), None, "size 0");
}

// ------------------------------------------------------------------ E16 (6.2)

/// E16: `-0` as a stated `S` or `A` is a form fault, though `num(-0)` is `num(0)` and the hash
/// would not change: in a path node or a part's top-leaf fields (`part_sums`) it is
/// `E_ROOT_PATH` (vector `result/bad-path-minus-zero` of the next draft). Every node of `z` is 0,
/// so a walk that read `-0` as 0 would reach the root.
#[test]
fn e16_minus_zero_in_a_path() {
    let r = with_zeros();
    let x = z_receipt(&r, 0);
    assert_eq!(r.verify(&x).unwrap(), r.id(), "control");
    for name in ["S", "A"] {
        assert_eq!(code(r.verify(&with_path_node(&x, 0, name, "-0"))), "E_ROOT_PATH", "path node {name}");
        assert_eq!(code(r.verify(&with_part_sums(&x, name, "-0"))), "E_ROOT_PATH", "part_sums {name}");
    }
}

/// E16: in 9.3 step 0, a part's top-leaf `S` or `A` of `-0` is `E_ROOT_PATH` (vector
/// `audit/bad-sums-minus-zero` of the next draft).
#[test]
fn e16_minus_zero_in_step_0() {
    let r = with_zeros();
    let keys = r.keys();
    let held = Held::new(&r.object, &r.job, &keys);
    assert_eq!(code(roots::check_sums(&held, &z_sums(&r, "-0", "0"))), "E_ROOT_PATH", "S");
    assert_eq!(code(roots::check_sums(&held, &z_sums(&r, "0", "-0"))), "E_ROOT_PATH", "A");
}

/// E16: in an entry, `sum` or `abs_sum` of `-0` is `E_ROOT_MANIFEST` (5.7, as before).
#[test]
fn e16_minus_zero_in_an_entry() {
    let e = z_entry(18);
    assert!(roots::check_entry(&e, 2).is_ok(), "control");
    assert_eq!(code(roots::check_entry(&with(&e, "sum", string("-0")), 2)), "E_ROOT_MANIFEST", "sum");
    assert_eq!(code(roots::check_entry(&with(&e, "abs_sum", string("-0")), 2)), "E_ROOT_MANIFEST", "abs_sum");
}
