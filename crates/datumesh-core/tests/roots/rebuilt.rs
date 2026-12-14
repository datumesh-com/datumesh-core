//! The rebuild of `result/example` that the root tests share: `Rebuilt`, its seal and its paths.
#![allow(dead_code)] // each test binary that includes this file uses part of it

use datumesh_core::json::Value;
use datumesh_core::roots::{self, Held, RootResult};
use datumesh_core::{verify_ed25519, Keys, SigningKey};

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
