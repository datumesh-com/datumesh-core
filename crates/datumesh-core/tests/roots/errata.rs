//! The cases of `roots_errata.rs`: E1, E2, M8 and `sign_object`. E2's cases read the
//! declarations from a key document, as E6 asks; E15 is pinned by `e1_what_a_read_must_still_name`.
//! The rebuild here is shared with `errata_e5_e16.rs`.

use datumesh_core::json::Value;
use datumesh_core::roots::{self, Held, RootResult};
use datumesh_core::{inherit_licence, verify_ed25519, Declaration, Declarations, Keys, SigningKey};

use super::support::*;

pub(crate) const FIRST_PARTY: &str = "results.example.org";

pub(crate) fn code<T: core::fmt::Debug>(r: RootResult<T>) -> String {
    match r {
        Ok(v) => format!("not refused: {v:?}"),
        Err(e) => e.code_str().to_string(),
    }
}

/// The test key that signs the rebuilt root objects. It replaces the first party's key
/// document; the publisher's (data.example.org) is untouched, so the input receipts keep their
/// own signatures.
pub(crate) fn key() -> SigningKey {
    SigningKey::from_seed(&[0x5e; 32])
}

/// `result/example`, taken apart so that a case can change it and seal it again.
pub(crate) struct Rebuilt {
    pub(crate) object: Value,
    pub(crate) job: Value,
    pub(crate) entries: Vec<Value>,
    pub(crate) tops: Vec<[u8; 32]>,
    pub(crate) docs: Value,
    pub(crate) dictionaries: Value,
    pub(crate) receipts: Vec<Value>,
}

pub(crate) fn example() -> Rebuilt {
    let all = vectors();
    let x = by_id(&all, "result/example");
    let (inp, exp) = (m(x, "input"), m(x, "expect"));
    Rebuilt {
        object: m(inp, "object").clone(),
        job: m(inp, "job").clone(),
        entries: arr(m(exp, "entries")).to_vec(),
        tops: arr(m(exp, "top_leaves")).iter().map(|t| hex32(s(t))).collect(),
        docs: m(inp, "key_documents").clone(),
        dictionaries: m(inp, "dictionaries").clone(),
        receipts: arr(m(exp, "receipts")).to_vec(),
    }
}

impl Rebuilt {
    pub(crate) fn set_asof(&mut self, asof: &str) {
        self.job = with(&self.job, "asof", string(asof));
        self.object = with(&self.object, "asof", string(asof));
    }

    pub(crate) fn set_issued(&mut self, issued: &str) {
        self.object = with(&self.object, "issued", string(issued));
    }

    pub(crate) fn functions(&self) -> usize {
        arr(m(&self.job, "functions")).len()
    }

    pub(crate) fn part_size(&self) -> u64 {
        1 << int(m(&self.object, "part_bits"))
    }

    /// Recomputes every hash and count of the object from the job, the entries and the top
    /// leaves (5.4, 6.3, 8.3, 9.7), names the test key, and signs.
    pub(crate) fn seal(&mut self) {
        let nf = self.functions();
        let (mut parts, mut cells, mut input_parts) = (0u64, 0u64, 0usize);
        for e in &self.entries[..nf] {
            parts += int(m(e, "parts"));
            cells += int(m(e, "size"));
            if ms(e, "role") == "input" {
                input_parts += int(m(e, "parts")) as usize;
            }
        }
        let inputs_root = if input_parts == 0 { h(b"") } else { mth(&self.tops[..input_parts]) };
        self.job = with(&self.job, "inputs_root", string(&to_hex(&inputs_root)));
        let hashes: Vec<[u8; 32]> = self.entries.iter().map(entry_hash).collect();
        let k = key();
        let mut o = without(&self.object, &["sig"]);
        for (name, v) in [
            ("job", to_hex(&h(&self.job.to_jcs()))),
            ("manifest_root", to_hex(&mth(&hashes))),
            ("root", to_hex(&mth(&self.tops))),
            ("inputs_root", to_hex(&inputs_root)),
            ("entries", self.entries.len().to_string()),
            ("parts", parts.to_string()),
            ("cells", cells.to_string()),
            ("computed_by", format!("{FIRST_PARTY}#{}", k.key_id())),
        ] {
            o = with(&o, name, string(&v));
        }
        let doc = object(vec![
            ("host", string(FIRST_PARTY)),
            (
                "keys",
                Value::Array(vec![object(vec![
                    ("alg", string("ed25519")),
                    ("id", string(k.key_id())),
                    ("public", string(&to_hex(&k.public_key()))),
                    ("valid_from", string("2020-01-01T00:00:00.000000Z")),
                ])]),
            ),
            ("proto", string("datumesh/1")),
        ]);
        self.docs = with(&self.docs, FIRST_PARTY, doc);
        let sig = roots::sign_object(&o, &k).unwrap_or_else(|e| panic!("sign_object: {e}"));
        self.object = with(&o, "sig", string(&sig));
        // The signature is checked here with core alone, so a failure below is the rule's.
        let sig64: [u8; 64] = hex(&sig).try_into().expect("128 hex");
        assert!(verify_ed25519(&k.public_key(), &object_body(&self.object), &sig64), "sign_object signs the JCS");
    }

    pub(crate) fn keys(&self) -> Keys {
        keys_from(&self.docs)
    }

    pub(crate) fn id(&self) -> String {
        to_hex(&h(&object_body(&self.object)))
    }

    pub(crate) fn verify(&self, receipt: &Value) -> RootResult<String> {
        let keys = self.keys();
        roots::verify_receipt(&Held::new(&self.object, &self.job, &keys).with_dictionaries(&self.dictionaries), receipt)
    }

    pub(crate) fn manifest(&self) -> RootResult<String> {
        let keys = self.keys();
        let entries = Value::Array(self.entries.clone());
        let held = Held::new(&self.object, &self.job, &keys).with_dictionaries(&self.dictionaries);
        roots::check_manifest(&held, &entries, Some(&self.tops))
    }

    /// The example's receipt of `function` at `index`, with its paths for the trees as they
    /// are now.
    pub(crate) fn receipt(&self, function: &str, index: u64) -> Value {
        let r = self
            .receipts
            .iter()
            .find(|r| ms(r, "function") == function && int(m(r, "index")) == index)
            .unwrap_or_else(|| panic!("no receipt {function} {index}"));
        self.repath(r)
    }

    pub(crate) fn repath(&self, r: &Value) -> Value {
        let hashes: Vec<[u8; 32]> = self.entries.iter().map(entry_hash).collect();
        let ei = int(m(r, "entry_index")) as usize;
        let top = (int(m(m(r, "entry"), "base")) + int(m(r, "index")) / self.part_size()) as usize;
        let hexes = |p: Vec<[u8; 32]>| Value::Array(p.iter().map(|x| string(&to_hex(x))).collect());
        let r = with(r, "manifest_path", hexes(proof(&hashes, ei)));
        with(&r, "top_path", hexes(proof(&self.tops, top)))
    }
}

pub(crate) fn empty() -> Value {
    Value::Object(Vec::new())
}

pub(crate) fn read(function: &str, select: Value) -> Value {
    object(vec![("function", string(function)), ("select", select)])
}

pub(crate) fn output(label: &str, reads: Vec<Value>) -> Value {
    object(vec![("output", string(label)), ("reads", Value::Array(reads)), ("role", string("output"))])
}

// ------------------------------------------------------------------ the rebuild itself

/// The control: `result/example` sealed again under the test key, with nothing else changed,
/// verifies every one of its 57 receipts and its whole manifest.
#[test]
fn control_the_example_sealed_again_verifies() {
    let mut r = example();
    r.seal();
    let id = r.id();
    for x in &r.receipts {
        let got = r.verify(&r.repath(x)).unwrap_or_else(|e| panic!("{} {}: {e}", ms(x, "function"), ms(x, "index")));
        assert_eq!(got, id);
    }
    assert_eq!(r.manifest().unwrap(), id);
    let keys = r.keys();
    assert_eq!(roots::check_object(&r.object, &keys).unwrap(), id);
}

/// `sign_object` signs only for the key `computed_by` names.
#[test]
fn sign_object_needs_the_named_key() {
    let mut r = example();
    r.seal();
    let other = SigningKey::from_seed(&[0x5f; 32]);
    assert_eq!(code(roots::sign_object(&without(&r.object, &["sig"]), &other)), "E_KEY_UNKNOWN");
    assert_eq!(code(roots::sign_object(&string("not an object"), &key())), "E_SCHEMA");
}

// ------------------------------------------------------------------ M8 (section 13, 9.1 step 7)

const EARLIER: &str = "2026-12-03T00:00:00.000000Z";

/// An input receipt whose `asof` is after the result's `asof` is `E_ROOT_INPUT`, not SPEC
/// 10.1 step 7.5's `E_TIME_ORDER`. The receipts of `face` have `asof` 2026-12-04; the result's
/// is moved to 2026-12-03. A computed cell of the same result still verifies.
#[test]
fn m8_input_after_the_results_asof_is_e_root_input() {
    let mut r = example();
    r.set_asof(EARLIER);
    r.seal();
    let face = r.receipt("local.invalid/face", 0);
    assert_eq!(ms(m(&face, "receipt"), "asof"), "2026-12-04T00:00:00.000000Z");
    assert_eq!(code(r.verify(&face)), "E_ROOT_INPUT");
    assert_eq!(r.verify(&r.receipt("local.invalid/value", 0)).unwrap(), r.id(), "a computed cell is not an input");
}

/// Both rules of 9.1 step 7 broken at once: the receipt's `asof` is after the result's, and its
/// `issued` (2026-12-04) after the result's `issued` (moved to 2026-12-03T12). The `asof` rule
/// comes first, so the answer is `E_ROOT_INPUT`; a verifier that reports the `asof` relation as
/// SPEC's `E_TIME_ORDER` (M8), or checks `issued` first, fails here.
#[test]
fn m8_the_asof_rule_comes_before_the_issued_rule() {
    let mut r = example();
    r.set_asof(EARLIER);
    r.set_issued("2026-12-03T12:00:00.000000Z");
    r.seal();
    let face = r.receipt("local.invalid/face", 0);
    assert_eq!(ms(m(&face, "receipt"), "issued"), "2026-12-04T00:00:00.000000Z");
    assert_eq!(code(r.verify(&face)), "E_ROOT_INPUT");
}

/// "At or before": a receipt whose `asof` equals the result's passes (the example), and so
/// does one whose `issued` equals the result's `issued`.
#[test]
fn m8_boundaries_pass() {
    let mut r = example();
    r.seal();
    assert_eq!(r.verify(&r.receipt("local.invalid/face", 0)).unwrap(), r.id(), "asof equal");
    let mut r = example();
    r.set_issued("2026-12-04T00:00:00.000000Z");
    r.seal();
    assert_eq!(r.verify(&r.receipt("local.invalid/face", 0)).unwrap(), r.id(), "issued equal");
}

// ------------------------------------------------------------------ E1 (5.5, 5.7, 9.7)

const HIST: &str = "local.invalid/hist";

/// `local.invalid/hist()` = number 0, a function of no arguments, its preimage `hand.json`'s
/// `leaf/cell-no-args`.
fn hist_entry(base: u64) -> Value {
    object(vec![
        ("base", string(&base.to_string())),
        ("fn_hash", string(&"6".repeat(64))),
        ("function", string(HIST)),
        ("groups", Value::Array(vec![])),
        ("parts", string("1")),
        ("role", string("computed")),
        ("size", string("1")),
        ("tree", string("plain")),
        ("type", string("number")),
    ])
}

/// The example with `hist` added as its last function, and an output `hist` with `reads`.
fn with_hist(reads: Vec<Value>) -> Rebuilt {
    let mut r = example();
    let nf = r.functions();
    let base: u64 = r.entries[..nf].iter().map(|e| int(m(e, "parts"))).sum();
    assert_eq!(base, 18);
    let mut fs = arr(m(&r.job, "functions")).to_vec();
    fs.push(object(vec![("fn_hash", string(&"6".repeat(64))), ("name", string(HIST)), ("role", string("computed"))]));
    r.job = with(&r.job, "functions", Value::Array(fs));
    let mut outs = arr(m(&r.job, "outputs")).to_vec();
    outs.push(string("hist"));
    r.job = with(&r.job, "outputs", Value::Array(outs));
    let entry = hist_entry(base);
    r.entries.insert(nf, entry.clone());
    r.entries.push(output("hist", reads));
    let pre = hand_json().into_iter().find(|(k, _)| k == "leaf/cell-no-args").expect("leaf/cell-no-args").1;
    let leaf = h(&hex(&pre));
    let mut top = vec![0x05];
    top.extend_from_slice(&entry_hash(&entry));
    top.extend_from_slice(&0u32.to_le_bytes());
    top.extend_from_slice(&leaf);
    r.tops.push(h(&top));
    r.seal();
    r
}

fn hist_receipt(r: &Rebuilt) -> Value {
    let nf = r.functions();
    let hashes: Vec<[u8; 32]> = r.entries.iter().map(entry_hash).collect();
    let hexes = |p: Vec<[u8; 32]>| Value::Array(p.iter().map(|x| string(&to_hex(x))).collect());
    object(vec![
        ("function", string(HIST)),
        ("args", Value::Array(vec![])),
        ("type", string("number")),
        ("value", string("0")),
        ("entry", r.entries[nf - 1].clone()),
        ("entry_index", string(&(nf - 1).to_string())),
        ("manifest_path", hexes(proof(&hashes, nf - 1))),
        ("index", string("0")),
        ("part", string("0")),
        ("part_path", Value::Array(vec![])),
        ("top_path", hexes(proof(&r.tops, r.tops.len() - 1))),
    ])
}

/// E1: an output entry's `select` may be `{}` (5.7's form).
#[test]
fn e1_an_empty_select_is_a_form_of_5_7() {
    assert!(roots::check_output(&output("hist", vec![read(HIST, empty())])).is_ok());
    assert!(roots::check_output(&output("values", vec![read("local.invalid/value", empty())])).is_ok());
    // What E1 does not change: a select is still an object, present, and reads is not empty.
    assert_eq!(code(roots::check_output(&output("hist", vec![read(HIST, Value::Array(vec![]))]))), "E_ROOT_MANIFEST");
    let no_select = object(vec![("function", string(HIST))]);
    assert_eq!(code(roots::check_output(&output("hist", vec![no_select]))), "E_ROOT_MANIFEST");
    assert_eq!(code(roots::check_output(&output("hist", vec![]))), "E_ROOT_MANIFEST");
}

/// E1: the only read of a function of no arguments. A result with `hist()` and an output
/// reading it with `select: {}` passes the whole-manifest check with its top leaves, and the
/// cell of `hist` verifies, as does a cell of the example under the new trees.
#[test]
fn e1_a_function_of_no_arguments_is_read_with_an_empty_select() {
    let r = with_hist(vec![read(HIST, empty())]);
    assert_eq!((ms(&r.object, "cells"), ms(&r.object, "parts"), ms(&r.object, "entries")), ("58", "19", "12"));
    let id = r.id();
    assert_eq!(r.manifest().unwrap(), id);
    assert_eq!(r.verify(&hist_receipt(&r)).unwrap(), id);
    assert_eq!(r.verify(&r.receipt("local.invalid/value", 13)).unwrap(), id);
}

/// E1: an empty select on a function with arguments reads it whole (the example's
/// `values_st0` changed to read all of `value`).
#[test]
fn e1_an_empty_select_reads_a_function_whole() {
    let mut r = example();
    let last = r.entries.len() - 1;
    assert_eq!(ms(&r.entries[last], "output"), "values_st0");
    r.entries[last] = output("values_st0", vec![read("local.invalid/value", empty())]);
    r.seal();
    assert_eq!(r.manifest().unwrap(), r.id());
}

/// E1 leaves 9.7's checks of a read as they were: the function must be the job's, and a
/// selected key the function's. Both are `E_ROOT_MANIFEST`. E15 confirms the first case: a
/// non-empty `select` on a function with no arguments names a key it does not have.
#[test]
fn e1_what_a_read_must_still_name() {
    let r = with_hist(vec![read(HIST, object(vec![("x", object(vec![("value", string("0"))]))]))]);
    assert_eq!(code(r.manifest()), "E_ROOT_MANIFEST", "a key on a function of no arguments");
    let r = with_hist(vec![read("local.invalid/nope", empty())]);
    assert_eq!(code(r.manifest()), "E_ROOT_MANIFEST", "an empty select on a function not in the job");
}

// ------------------------------------------------------------------ E2 (8.4)

pub(crate) const RESTRICTED: &str = "https://data.example.org/terms";
pub(crate) const ISSUED: &str = "2026-12-05T00:00:00.000000Z";

pub(crate) fn job(names: &[(&str, &str)]) -> Value {
    let fs = names
        .iter()
        .enumerate()
        .map(|(k, (name, role))| {
            object(vec![
                ("fn_hash", string(&format!("{:x}", 10 + k).repeat(64))),
                ("name", string(name)),
                ("role", string(role)),
            ])
        })
        .collect();
    object(vec![
        ("arithmetic", string("decimal34")),
        ("asof", string("2026-12-04T00:00:00.000000Z")),
        ("functions", Value::Array(fs)),
        ("inputs_root", string(&"0".repeat(64))),
        ("outputs", Value::Array(vec![])),
    ])
}

const IN_MID_LAST: [(&str, &str); 3] =
    [("local.invalid/face", "input"), ("local.invalid/mid", "computed"), ("local.invalid/last", "computed")];
const IN_LAST_MID: [(&str, &str); 3] =
    [("local.invalid/face", "input"), ("local.invalid/last", "computed"), ("local.invalid/mid", "computed")];

pub(crate) fn declared(name: &str, to: Option<&str>) -> Declarations {
    let mut d = Declarations::new();
    d.insert(name, Declaration::new(RESTRICTED, "2020-01-01T00:00:00.000000Z", to).unwrap()).unwrap();
    d
}

/// A key document for `host`, with the test key and, when given, `declarations` (SPEC 9.2).
pub(crate) fn key_document(host: &str, declarations: Option<&Declarations>) -> Value {
    let k = key();
    let mut members = vec![
        ("host", string(host)),
        (
            "keys",
            Value::Array(vec![object(vec![
                ("alg", string("ed25519")),
                ("id", string(k.key_id())),
                ("public", string(&to_hex(&k.public_key()))),
                ("valid_from", string("2020-01-01T00:00:00.000000Z")),
            ])]),
        ),
        ("proto", string("datumesh/1")),
    ];
    if let Some(d) = declarations {
        members.push(("declarations", d.to_value()));
    }
    object(members)
}

/// `docs` as `Keys`, each document checked by core first, so a refusal below is the rule's.
pub(crate) fn checked_keys(docs: &[(&str, Value)]) -> Keys {
    let docs = object(docs.to_vec());
    let keys = keys_from(&docs);
    for (host, _) in docs.as_object().unwrap() {
        keys.get_document(host).unwrap_or_else(|e| panic!("the key document of {host}: {e}"));
    }
    keys
}

/// `result_licence`, and core's `inherit_licence` called with the job's last function's name:
/// they must agree. The declarations are in the key document of the host of the last
/// function's namespace, `local.invalid` here (E6); with `None` that document declares nothing.
fn licence(names: &[(&str, &str)], licences: &[&str], d: Option<&Declarations>, own: &str) -> RootResult<String> {
    let keys = checked_keys(&[("local.invalid", key_document("local.invalid", d))]);
    let got = roots::result_licence(&job(names), licences, &keys, ISSUED, own);
    let last = names.last().unwrap().0;
    let core = inherit_licence(licences.iter(), d, last, ISSUED, own);
    match &got {
        Ok(l) => assert_eq!(core.licence.as_deref(), Some(l.as_str()), "core with {last}"),
        Err(e) if e.code_str() == "E_ROOT_LICENCE" => assert!(core.licence.is_none(), "core with {last}"),
        Err(_) => {}
    }
    got
}

/// E2: with a restricted input, the declaration that counts is the one for the last function
/// of the job's `functions`.
#[test]
fn e2_the_declaration_on_the_last_function_counts() {
    let lic = [RESTRICTED, "CC-BY-4.0"];
    let d = declared("local.invalid/last", None);
    assert_eq!(licence(&IN_MID_LAST, &lic, Some(&d), "CC0-1.0").unwrap(), RESTRICTED);
    // The same declarations, with `mid` last: not declared for the result.
    assert_eq!(code(licence(&IN_LAST_MID, &lic, Some(&d), "CC0-1.0")), "E_ROOT_LICENCE");
}

/// E2: a declaration on any other function gives no licence, nor does one on the last function
/// that closed before `issued`.
#[test]
fn e2_other_declarations_give_no_licence() {
    let lic = [RESTRICTED];
    for other in ["local.invalid/mid", "local.invalid/face"] {
        let d = declared(other, None);
        assert_eq!(code(licence(&IN_MID_LAST, &lic, Some(&d), "CC0-1.0")), "E_ROOT_LICENCE", "{other}");
    }
    let closed = declared("local.invalid/last", Some("2026-01-01T00:00:00.000000Z"));
    assert_eq!(code(licence(&IN_MID_LAST, &lic, Some(&closed), "CC0-1.0")), "E_ROOT_LICENCE", "closed");
    assert_eq!(code(licence(&IN_MID_LAST, &lic, None, "CC0-1.0")), "E_ROOT_LICENCE", "a document declaring nothing");
}

/// E2: with open inputs, or none, the name has no effect.
#[test]
fn e2_open_inputs_and_no_inputs() {
    let d = declared("local.invalid/mid", None);
    assert_eq!(licence(&IN_MID_LAST, &["CC0-1.0", "CC-BY-4.0"], Some(&d), "CC0-1.0").unwrap(), "CC-BY-4.0");
    assert_eq!(licence(&IN_LAST_MID, &["CC0-1.0", "CC-BY-4.0"], None, "CC0-1.0").unwrap(), "CC-BY-4.0");
    let pure = [("local.invalid/kr", "computed"), ("local.invalid/ym", "computed")];
    assert_eq!(licence(&pure, &[], None, "CC0-1.0").unwrap(), "CC0-1.0", "the first party's own (result/no-inputs)");
}

/// The job is read by its 5.7 form first.
#[test]
fn e2_a_malformed_job_is_e_root_manifest() {
    let bad = with(&job(&IN_MID_LAST), "functions", Value::Array(vec![]));
    assert_eq!(code(roots::result_licence(&bad, &["CC-BY-4.0"], &Keys::new(), ISSUED, "CC0-1.0")), "E_ROOT_MANIFEST");
}
