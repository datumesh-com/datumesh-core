//! Feature `roots` with `sign`: the maker of result roots (the test writer's brief, planner
//! 2026-12-14). It is open source, plain, holds everything in memory and builds once. It does not
//! exist yet, so these tests fail to compile today; the implementer writes it.
//!
//! The API these tests expect. The names follow `verify.rs`, `Held` and `roots/rebuilt.rs`:
//!
//! ```text
//! pub mod roots::make {
//!     pub struct Sealer;      // one result being built; consumed by `seal`
//!     pub struct Function;    // the layout of one function, as an entry's members (5.4)
//!     pub struct Group;       // one group of a function (5.1, 5.2)
//!     pub struct SealedRoot;  // the signed root object and everything receipts need
//!
//!     impl Sealer {
//!         /// `job`: the job of 8.3 with `asof`, `functions` and `outputs` (and `arithmetic`). A
//!         /// `inputs_root` it carries is ignored: the maker computes it (6.3) and writes it into
//!         /// the job it keeps. `host` is the first party's host, named by `computed_by`.
//!         /// Defaults: part_bits 16, own licence "CC0-1.0".
//!         pub fn new(job: Value, host: &str, key: SigningKey) -> Sealer;   // Function is Clone
//!         pub fn part_bits(self, bits: u8) -> Sealer;
//!         pub fn own_licence(self, licence: &str) -> Sealer;
//!         /// The layout of one function of the job (by its name). Refuses at once what a
//!         /// verifier's form check of the entry refuses, and a dictionary past 5.6.
//!         pub fn function(&mut self, name: &str, layout: Function) -> RootResult<()>;
//!         /// One cell. `args` are (name, value as the JSON the receipt carries: a string, or a
//!         /// boolean for a boolean). `receipt` is the publisher's signed receipt, for an input
//!         /// function's cell and only there. Any order of cells gives the same root.
//!         pub fn cell(&mut self, function: &str, args: &[(&str, Value)], value: Value,
//!                     receipt: Option<Value>) -> RootResult<()>;
//!         /// An output entry (5.5), as `{"output", "reads", "role"}`; in the job's order of labels.
//!         pub fn output(&mut self, entry: Value) -> RootResult<()>;
//!         /// Builds the manifest, the trees and the object; signs with `key`; `issued` is the
//!         /// time of signing. Refuses what a verifier would refuse of the result.
//!         pub fn seal(self, issued: &str) -> RootResult<SealedRoot>;
//!     }
//!     impl Function {
//!         pub fn new(ty: &str) -> Function;      // the value type of the function's cells
//!         pub fn sum_tree(self) -> Function;     // tree "sum" (number or integer only)
//!         pub fn group(self, g: Group) -> Function;
//!         pub fn size_column(self, function: &str, keys: &[&str]) -> Function;
//!         pub fn all_rows_traced(self) -> Function; // the member, `true`, on an input function
//!     }
//!     impl Group {
//!         pub fn regular(key: &str, ty: &str, lo: &str, hi: &str, step: &str) -> Group;
//!         /// A dictionary group. Its entries are, unless `with_entries` gives them, the distinct
//!         /// tuples of `from_keys` over the cells of `from_function`, in key order (5.2).
//!         pub fn dictionary(keys: &[&str], types: &[&str], from_function: &str, from_keys: &[&str]) -> Group;
//!         pub fn with_entries(self, entries: Vec<Vec<Value>>) -> Group;
//!     }
//!     impl SealedRoot {
//!         pub fn object(&self) -> &Value;            // the signed root object
//!         pub fn job(&self) -> &Value;               // with its inputs_root
//!         pub fn entries(&self) -> &[Value];         // functions, then outputs
//!         pub fn top_leaves(&self) -> &[[u8; 32]];
//!         pub fn dictionaries(&self) -> &Value;      // {"<root hex>": [[v, ...], ...]}
//!         pub fn id(&self) -> String;                // 8.1
//!         /// A receipt (9.1) for the cell of `function` at `args`; `E_ROOT_PLACE` for a key with
//!         /// no place.
//!         pub fn receipt(&self, function: &str, args: &[(&str, Value)]) -> RootResult<Value>;
//!     }
//! }
//! ```
//!
//! What a refusal is, where the spec names no vector, is this file's choice, and it is written at
//! the case: a function with a missing cell is `E_ROOT_MANIFEST` (5.3's "dense" is the maker's own
//! test), a cell with no place `E_ROOT_PLACE`, a cell given twice `E_ROOT_PLACE`.
//!
//! Test 1 rebuilds `result/example` and `result/no-inputs` byte for byte from what each vector
//! carries: the cells are its receipts' cells, the layouts its entries' groups, and the key is
//! `gen_vectors.py`'s `seed_of(RES)`, so the whole object (`sig`, `computed_by`, id) is compared. The two are the only vectors that hold a root and the cells (the others hold
//! an object and a job, not the cells), and the count is pinned.
#![cfg(all(feature = "roots", feature = "sign"))]

#[path = "roots/support.rs"]
mod support;

use std::time::Instant;

use datumesh_core::json::{self, Value};
use datumesh_core::roots::make::{Function, Group, SealedRoot, Sealer};
use datumesh_core::roots::{self, Held, RootResult};
use datumesh_core::{Keys, SigningKey};
use support::*;

const FIRST_PARTY: &str = "results.example.org";

/// The vectors that hold a root and carry its cells (a receipt for each), as test 1 finds them.
const REBUILDABLE: usize = 2;

/// The vectors' first-party key: `gen_vectors.py`'s `seed_of(RES)`, SHA-256 of
/// `"draft4 test key: results.example.org"`.
fn vector_key() -> SigningKey {
    SigningKey::from_seed(&h(format!("draft4 test key: {FIRST_PARTY}").as_bytes()))
}

fn test_key() -> SigningKey {
    SigningKey::from_seed(&[0x5e; 32])
}

/// A key document for the first party's key, as the vectors' are.
fn doc_of(host: &str, k: &SigningKey) -> Value {
    object(vec![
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
    ])
}

type Args = Vec<(String, Value)>;
type CellIn = (String, Args, Value, Option<Value>);
type Order<'a> = &'a dyn Fn(&mut Vec<CellIn>);

/// What a vector carries for a rebuild.
struct Src {
    id: String,
    job: Value,
    object: Value,
    docs: Value,
    dictionaries: Value,
    entries: Vec<Value>,
    tops: Vec<[u8; 32]>,
    receipts: Vec<Value>,
    cells: Vec<CellIn>,
}

fn src(id: &str) -> Src {
    let all = vectors();
    let x = by_id(&all, id);
    let (inp, exp) = (m(x, "input"), m(x, "expect"));
    let receipts = arr(m(exp, "receipts")).to_vec();
    let cells = receipts
        .iter()
        .map(|r| {
            let args = arr(m(r, "args")).iter().map(|a| (ms(a, "name").to_string(), m(a, "value").clone())).collect();
            (ms(r, "function").to_string(), args, m(r, "value").clone(), r.get("receipt").cloned())
        })
        .collect();
    Src {
        id: id.to_string(),
        job: m(inp, "job").clone(),
        object: m(inp, "object").clone(),
        docs: m(inp, "key_documents").clone(),
        dictionaries: m(inp, "dictionaries").clone(),
        entries: arr(m(exp, "entries")).to_vec(),
        tops: arr(m(exp, "top_leaves")).iter().map(|t| hex32(s(t))).collect(),
        receipts,
        cells,
    }
}

fn names(v: &Value) -> Vec<&str> {
    arr(v).iter().map(s).collect()
}

/// The layout of a function as its entry states it. A dictionary's entries are not copied: the
/// maker derives them from the cells, and the test compares the result with the vector's.
fn layout(e: &Value) -> Function {
    let mut f = Function::new(ms(e, "type"));
    if ms(e, "tree") == "sum" {
        f = f.sum_tree();
    }
    for g in arr(m(e, "groups")) {
        let keys = names(m(g, "keys"));
        f = f.group(match g.get("regular") {
            Some(r) => Group::regular(keys[0], ms(g, "type"), ms(r, "lo"), ms(r, "hi"), ms(r, "step")),
            None => {
                let d = m(g, "dictionary");
                Group::dictionary(
                    &keys,
                    &names(m(d, "types")),
                    ms(m(d, "from"), "function"),
                    &names(m(m(d, "from"), "keys")),
                )
            }
        });
    }
    if let Some(c) = e.get("size_column") {
        f = f.size_column(s(c), &names(m(e, "size_keys")));
    }
    if e.get("all_rows_traced").is_some() {
        f = f.all_rows_traced();
    }
    f
}

fn as_args(a: &Args) -> Vec<(&str, Value)> {
    a.iter().map(|(n, v)| (n.as_str(), v.clone())).collect()
}

/// The maker, loaded with a source's job, layouts, cells and outputs. `part_bits` and `tweak`
/// (which may change a layout by function name) are the test's; `order` arranges the cells.
fn load(
    src: &Src,
    key: SigningKey,
    part_bits: u8,
    tweak: &dyn Fn(&str, Function) -> Function,
    order: &mut dyn FnMut(&mut Vec<CellIn>),
) -> RootResult<Sealer> {
    let mut mk = Sealer::new(src.job.clone(), FIRST_PARTY, key).part_bits(part_bits).own_licence("CC0-1.0");
    let nf = arr(m(&src.job, "functions")).len();
    for e in &src.entries[..nf] {
        mk.function(ms(e, "function"), tweak(ms(e, "function"), layout(e)))?;
    }
    let mut cells = src.cells.clone();
    order(&mut cells);
    for (f, a, v, r) in cells {
        mk.cell(&f, &as_args(&a), v, r)?;
    }
    for e in &src.entries[nf..] {
        mk.output(e.clone())?;
    }
    Ok(mk)
}

fn seal_src(src: &Src, key: SigningKey, part_bits: u8, tweak: &dyn Fn(&str, Function) -> Function) -> SealedRoot {
    let issued = ms(&src.object, "issued");
    let mk = load(src, key, part_bits, tweak, &mut |_| {}).unwrap_or_else(|e| panic!("{}: load: {e}", src.id));
    mk.seal(issued).unwrap_or_else(|e| panic!("{}: seal: {e}", src.id))
}

fn same(what: &str, got: &Value, want: &Value) {
    assert_eq!(got.to_jcs(), want.to_jcs(), "{what}\n got  {}\n want {}", to_jcs_text(got), to_jcs_text(want));
}

fn to_jcs_text(v: &Value) -> String {
    String::from_utf8_lossy(&v.to_jcs()).into_owned()
}

fn int_text(v: &Value) -> u8 {
    int(v) as u8
}

// 1. The vectors' inputs give the vectors' roots.

#[test]
fn vectors_that_hold_a_root_and_its_cells_are_rebuilt_byte_for_byte() {
    let all = vectors();
    let ids: Vec<String> = all
        .iter()
        .filter(|x| {
            let (i, e) = (x.get("input"), x.get("expect"));
            i.is_some_and(|i| i.get("object").is_some() && i.get("job").is_some())
                && e.is_some_and(|e| {
                    e.get("receipts").is_some() && e.get("top_leaves").is_some() && e.get("entries").is_some()
                })
        })
        .map(|x| id(x).to_string())
        .collect();
    assert_eq!(ids.len(), REBUILDABLE, "the vectors that carry a root and its cells: {ids:?}");
    let mut cells_checked = 0;
    for vid in &ids {
        let v = src(vid);
        let sealed = seal_src(&v, vector_key(), int_text(m(&v.object, "part_bits")), &|_, f| f);
        // The whole object, `sig`, `computed_by` and the id included, is the vector's.
        same(&format!("{vid}: the signed object"), sealed.object(), &v.object);
        assert_eq!(sealed.id(), to_hex(&h(&object_body(&v.object))), "{vid}: the id");
        let keys = keys_from(&v.docs);
        let id = roots::check_object(sealed.object(), &keys).unwrap_or_else(|e| panic!("{vid}: check_object: {e}"));
        assert_eq!(sealed.id(), id, "{vid}: the id is the verifier's");
        let mut job = v.job.clone();
        job = with(&job, "inputs_root", m(&v.object, "inputs_root").clone());
        same(&format!("{vid}: the job"), sealed.job(), &job);
        assert_eq!(sealed.entries(), &v.entries[..], "{vid}: the manifest");
        assert_eq!(sealed.top_leaves(), &v.tops[..], "{vid}: the top leaves");
        same(&format!("{vid}: the dictionaries"), sealed.dictionaries(), &v.dictionaries);
        for (f, a, _, _) in &v.cells {
            let want = v.receipts.iter().find(|r| ms(r, "function") == f && same_args(r, a)).expect("a receipt");
            let got = sealed.receipt(f, &as_args(a)).unwrap_or_else(|e| panic!("{vid}: receipt {f}: {e}"));
            same(&format!("{vid}: receipt of {f} {a:?}"), &got, want);
            cells_checked += 1;
        }
    }
    assert_eq!(cells_checked, 57 + 11, "every receipt of both vectors");
}

fn same_args(r: &Value, a: &Args) -> bool {
    let ra = arr(m(r, "args"));
    ra.len() == a.len()
        && ra.iter().all(|x| a.iter().any(|(n, v)| n == ms(x, "name") && v.to_jcs() == m(x, "value").to_jcs()))
}

// 2. Every root the maker makes, and every receipt it issues, passes the verifier.

fn keys_of(src: &Src, k: &SigningKey) -> Keys {
    keys_from(&with(&src.docs, FIRST_PARTY, doc_of(FIRST_PARTY, k)))
}

fn verify_all(v: &Src, sealed: &SealedRoot, k: &SigningKey, what: &str) {
    let keys = keys_of(v, k);
    let held = Held::new(sealed.object(), sealed.job(), &keys).with_dictionaries(sealed.dictionaries());
    let entries = Value::Array(sealed.entries().to_vec());
    roots::check_manifest(&held, &entries, Some(sealed.top_leaves()))
        .unwrap_or_else(|e| panic!("{what}: manifest: {e}"));
    let prepared = held.prepare().unwrap_or_else(|e| panic!("{what}: prepare: {e}"));
    for (f, a, _, _) in &v.cells {
        let r = sealed.receipt(f, &as_args(a)).unwrap_or_else(|e| panic!("{what}: receipt {f} {a:?}: {e}"));
        roots::verify_receipt(&held, &r).unwrap_or_else(|e| panic!("{what}: verify_receipt {f} {a:?}: {e}"));
        prepared.verify_receipt(&r).unwrap_or_else(|e| panic!("{what}: prepared {f} {a:?}: {e}"));
    }
}

#[test]
fn made_roots_verify_at_every_part_size() {
    // Part sizes 1, 2, 8, 2^16 and 2^32 (one part for everything): the dictionary groups, the sum
    // trees (face, kr, value) and the part boundaries all move.
    for id in ["result/example", "result/no-inputs"] {
        let v = src(id);
        for bits in [0u8, 1, 3, 16, 32] {
            let k = test_key();
            let sealed = seal_src(&v, test_key(), bits, &|_, f| f);
            assert_eq!(sealed.object().get("part_bits").map(s), Some(bits.to_string().as_str()));
            verify_all(&v, &sealed, &k, &format!("{id} part_bits {bits}"));
        }
    }
}

#[test]
fn a_made_root_with_an_all_rows_traced_input_verifies() {
    let v = src("result/example");
    let k = test_key();
    let sealed =
        seal_src(&v, test_key(), 2, &|name, f| if name == "local.invalid/hold" { f.all_rows_traced() } else { f });
    let hold = sealed.entries().iter().find(|e| ms(e, "function") == "local.invalid/hold").expect("hold");
    assert_eq!(hold.get("all_rows_traced"), Some(&Value::Bool(true)));
    assert!(
        sealed.entries().iter().filter(|e| e.get("all_rows_traced").is_some()).count() == 1,
        "the claim is on the one entry that asked for it"
    );
    verify_all(&v, &sealed, &k, "all_rows_traced");
}

#[test]
fn a_made_root_with_dictionary_group_and_sum_trees_has_them() {
    // The maker did not just copy the vector: the entries carry a dictionary group, a sum tree and
    // a size column, and the dictionaries it derived are the sorted distinct tuples.
    let v = src("result/example");
    let sealed = seal_src(&v, test_key(), 2, &|_, f| f);
    let entry = |n: &str| {
        sealed.entries().iter().find(|e| e.get("function").and_then(Value::as_str) == Some(n)).expect("entry").clone()
    };
    assert!(arr(m(&entry("local.invalid/value"), "groups")).iter().any(|g| g.get("dictionary").is_some()));
    assert_eq!(ms(&entry("local.invalid/value"), "tree"), "sum");
    assert_eq!(ms(&entry("local.invalid/value"), "size_column"), "local.invalid/face");
    assert_eq!(ms(&entry("local.invalid/kr"), "sum"), "12");
    assert_eq!(ms(&entry("local.invalid/kr"), "abs_sum"), "18");
    let dicts = sealed.dictionaries().as_object().expect("an object");
    assert_eq!(dicts.len(), 4, "four dictionaries: date, tenor, st and (j, n)");
    let pairs = m(sealed.dictionaries(), "3d337061d82b334c5140e8c7a2051761ef45ae31a6e5ceaa7099efe10cd65d84");
    assert_eq!(pairs.to_jcs(), br#"[["1","2"],["1","3"],["2","2"],["2","3"],["3","3"]]"#.to_vec());
}

#[test]
fn a_receipt_for_a_key_with_no_place_is_refused() {
    let v = src("result/example");
    let sealed = seal_src(&v, test_key(), 2, &|_, f| f);
    let c = |r: RootResult<Value>| r.err().map(|e| e.code_str().to_string());
    assert_eq!(c(sealed.receipt("local.invalid/face", &[("pos", string("7"))])), Some("E_ROOT_PLACE".into()));
    assert_eq!(c(sealed.receipt("local.invalid/face", &[("pos", string("2.5"))])), Some("E_ROOT_PLACE".into()));
    assert_eq!(c(sealed.receipt("local.invalid/face", &[("nope", string("1"))])), Some("E_ROOT_PLACE".into()));
    assert_eq!(c(sealed.receipt("local.invalid/hold", &[("st", string("5"))])), Some("E_ROOT_PLACE".into()));
}

// 3. Refusals, with the verifier's codes.

/// The first refusal of building `result/no-inputs`'s job with `f` applied to the maker, or
/// "made" when nothing is refused.
fn refusal(f: impl FnOnce(&mut Sealer) -> RootResult<()>) -> String {
    let v = src("result/no-inputs");
    let mut mk = Sealer::new(v.job.clone(), FIRST_PARTY, test_key()).part_bits(2).own_licence("CC0-1.0");
    let go = |mk: &mut Sealer| -> RootResult<()> {
        f(mk)?;
        Ok(())
    };
    if let Err(e) = go(&mut mk) {
        return e.code_str().to_string();
    }
    match mk.seal(ms(&v.object, "issued")) {
        Ok(_) => "made".to_string(),
        Err(e) => e.code_str().to_string(),
    }
}

/// The two functions of `result/no-inputs`, loaded with the vector's cells but for `skip`.
fn base(
    mk: &mut Sealer,
    tweak: &dyn Fn(&str, Function) -> Function,
    change: &mut dyn FnMut(&mut CellIn),
) -> RootResult<()> {
    let v = src("result/no-inputs");
    for e in &v.entries[..2] {
        mk.function(ms(e, "function"), tweak(ms(e, "function"), layout(e)))?;
    }
    for mut c in v.cells.clone() {
        change(&mut c);
        mk.cell(&c.0, &as_args(&c.1), c.2.clone(), c.3.clone())?;
    }
    mk.output(v.entries[2].clone())
}

#[test]
fn the_unchanged_no_inputs_build_is_made() {
    assert_eq!(refusal(|mk| base(mk, &|_, f| f, &mut |_| {})), "made");
}

#[test]
fn a_dictionary_over_the_largest_size_is_refused() {
    // 65,537 entries (5.6, `result/bad-dictionary-refused`): by name, when the function is given.
    let mut mk = Sealer::new(mk_job_keys(), FIRST_PARTY, test_key()).part_bits(16);
    let keys_fn = Function::new("number").group(Group::regular("k", "number", "0", "0", "1"));
    mk.function("local.invalid/keys", keys_fn).expect("the input function is fine");
    let entries: Vec<Vec<Value>> = (0..=65_536u32).map(|n| vec![string(&n.to_string())]).collect();
    let big = Function::new("number")
        .group(Group::dictionary(&["k"], &["number"], "local.invalid/keys", &["k"]).with_entries(entries));
    let e = mk.function("local.invalid/kr", big).expect_err("65,537 entries are refused");
    assert_eq!(e.code_str(), "E_ROOT_DICT");
    // 65,536 are not (the numbers 0 to 65,535 take 644,251 bytes, under 1 MiB).
    let mut ok = Sealer::new(mk_job_keys(), FIRST_PARTY, test_key()).part_bits(16);
    ok.function("local.invalid/keys", Function::new("number").group(Group::regular("k", "number", "0", "0", "1")))
        .expect("ok");
    let entries: Vec<Vec<Value>> = (0..65_536u32).map(|n| vec![string(&n.to_string())]).collect();
    let fine = Function::new("number")
        .group(Group::dictionary(&["k"], &["number"], "local.invalid/keys", &["k"]).with_entries(entries));
    ok.function("local.invalid/kr", fine).expect("65,536 entries are not refused by the form check");
}

fn mk_job_keys() -> Value {
    let v = src("result/no-inputs");
    with(
        &v.job,
        "functions",
        Value::Array(vec![
            object(vec![
                ("fn_hash", string(&"1".repeat(64))),
                ("name", string("local.invalid/keys")),
                ("role", string("input")),
            ]),
            object(vec![
                ("fn_hash", string(&"4".repeat(64))),
                ("name", string("local.invalid/kr")),
                ("role", string("computed")),
            ]),
        ]),
    )
}

#[test]
fn a_dictionary_over_a_megabyte_is_refused() {
    // 1,025 strings of 1,024 bytes (`manifest/bad-dictionary-bytes`): under 65,536 entries, over 1 MiB.
    let mut mk = Sealer::new(mk_job_keys(), FIRST_PARTY, test_key()).part_bits(16);
    mk.function("local.invalid/keys", Function::new("string").group(Group::regular("k", "integer", "0", "0", "1")))
        .expect("ok");
    let entries: Vec<Vec<Value>> = (0..1025u32).map(|n| vec![string(&format!("{n:04}{}", "x".repeat(1020)))]).collect();
    let big = Function::new("number")
        .group(Group::dictionary(&["k"], &["string"], "local.invalid/keys", &["k"]).with_entries(entries));
    let e = mk.function("local.invalid/kr", big).expect_err("over 1 MiB");
    assert_eq!(e.code_str(), "E_ROOT_DICT");
}

#[test]
fn an_empty_function_is_refused() {
    // No cell at all for a function that has places: `tree/bad-empty` (5.3 dense, 6.1).
    let v = src("result/no-inputs");
    let skip = |c: &CellIn| c.0 == "local.invalid/ym";
    let code = refusal(|mk| {
        for e in &v.entries[..2] {
            mk.function(ms(e, "function"), layout(e))?;
        }
        for c in v.cells.iter().filter(|c| !skip(c)) {
            mk.cell(&c.0, &as_args(&c.1), c.2.clone(), c.3.clone())?;
        }
        mk.output(v.entries[2].clone())
    });
    assert_eq!(code, "E_ROOT_MANIFEST");
    // A dictionary with no entry: `entries` is 1 to 65,536 (5.7).
    let mut mk = Sealer::new(mk_job_keys(), FIRST_PARTY, test_key());
    mk.function("local.invalid/keys", Function::new("number").group(Group::regular("k", "number", "0", "0", "1")))
        .expect("ok");
    let none = Function::new("number")
        .group(Group::dictionary(&["k"], &["number"], "local.invalid/keys", &["k"]).with_entries(vec![]));
    assert_eq!(mk.function("local.invalid/kr", none).expect_err("no entries").code_str(), "E_ROOT_MANIFEST");
    // A function with a missing cell (4 of 5, the generator's own refusal).
    let mut missing = false;
    let code = refusal(|mk| {
        for e in &v.entries[..2] {
            mk.function(ms(e, "function"), layout(e))?;
        }
        for c in &v.cells {
            if c.0 == "local.invalid/kr" && !missing {
                missing = true;
                continue;
            }
            mk.cell(&c.0, &as_args(&c.1), c.2.clone(), c.3.clone())?;
        }
        mk.output(v.entries[2].clone())
    });
    assert_eq!(code, "E_ROOT_MANIFEST");
}

#[test]
fn a_value_that_is_not_a_value_is_refused() {
    // The lexical checks of 3, first the JSON kind (E18). Each case changes one cell of kr
    // (integer) or ym (number cells with year and month keys).
    let bad = |f: &str, ix: usize, change: &dyn Fn(&mut CellIn)| {
        let mut n = 0;
        refusal(|mk| {
            base(mk, &|_, x| x, &mut |c: &mut CellIn| {
                if c.0 == f {
                    if n == ix {
                        change(c);
                    }
                    n += 1;
                }
            })
        })
    };
    let val = |c: &mut CellIn, v: Value| c.2 = v;
    assert_eq!(bad("local.invalid/ym", 0, &|c| val(c, string("1.0"))), "E_CANON_NUMBER");
    assert_eq!(bad("local.invalid/ym", 0, &|c| val(c, string("01"))), "E_CANON_NUMBER");
    assert_eq!(bad("local.invalid/ym", 0, &|c| val(c, string("-0"))), "E_CANON_NUMBER");
    assert_eq!(bad("local.invalid/ym", 0, &|c| val(c, string("1e3"))), "E_CANON_NUMBER");
    assert_eq!(bad("local.invalid/ym", 0, &|c| val(c, string(&"9".repeat(129)))), "E_CANON_LIMIT");
    assert_eq!(bad("local.invalid/ym", 0, &|c| val(c, Value::Bool(true))), "E_CANON_TYPE");
    assert_eq!(bad("local.invalid/ym", 0, &|c| val(c, json::parse(b"1").expect("a JSON number"))), "E_CANON_TYPE");
    assert_eq!(bad("local.invalid/kr", 0, &|c| val(c, string("1.5"))), "E_CANON_INTEGER");
    assert_eq!(bad("local.invalid/kr", 0, &|c| val(c, string("-0"))), "E_CANON_INTEGER");
    // An argument is a value too: a year `0000`, a month `2025-13`, a JSON number.
    assert_eq!(bad("local.invalid/ym", 0, &|c| c.1[1].1 = string("0000")), "E_CANON_YEAR");
    assert_eq!(bad("local.invalid/ym", 0, &|c| c.1[0].1 = string("2025-13")), "E_CANON_MONTH");
    assert_eq!(bad("local.invalid/kr", 0, &|c| c.1[0].1 = json::parse(b"1").expect("number")), "E_CANON_TYPE");
}

#[test]
fn a_dictionary_key_that_is_not_a_value_is_refused() {
    let mut mk = Sealer::new(mk_job_keys(), FIRST_PARTY, test_key());
    mk.function("local.invalid/keys", Function::new("number").group(Group::regular("k", "number", "0", "0", "1")))
        .expect("ok");
    let g =
        Group::dictionary(&["k"], &["number"], "local.invalid/keys", &["k"]).with_entries(vec![vec![string("1.0")]]);
    let e = mk.function("local.invalid/kr", Function::new("number").group(g)).expect_err("1.0");
    assert_eq!(e.code_str(), "E_CANON_NUMBER");
    let g = Group::dictionary(&["k"], &["number"], "local.invalid/keys", &["k"])
        .with_entries(vec![vec![string("2")], vec![string("1")]]);
    let e = mk.function("local.invalid/kr", Function::new("number").group(g)).expect_err("unsorted");
    assert_eq!(e.code_str(), "E_ROOT_DICT");
}

#[test]
fn the_maker_never_makes_a_root_the_verifier_refuses() {
    // Each case is a build the spec refuses, with the code of the vector that names it (or this
    // file's choice, written at the top). Not one is made.
    let step = |lo: &str, hi: &str, st: &str| -> Function {
        Function::new("integer").sum_tree().group(Group::regular("k", "integer", lo, hi, st))
    };
    let ln = |t: &dyn Fn(&str, Function) -> Function| refusal(|mk| base(mk, t, &mut |_| {}));
    let on_kr = |f: Function| move |n: &str, x: Function| if n == "local.invalid/kr" { f.clone() } else { x };
    // The range's form: 5.1 (`result/bad-range-*`, `bad-step-*`).
    assert_eq!(ln(&on_kr(step("3", "1", "1"))), "E_ROOT_MANIFEST");
    assert_eq!(ln(&on_kr(step("1", "3", "0"))), "E_ROOT_MANIFEST");
    assert_eq!(ln(&on_kr(step("1", "3", "-1"))), "E_ROOT_MANIFEST");
    assert_eq!(ln(&on_kr(step("1", "4", "2"))), "E_ROOT_MANIFEST");
    assert_eq!(ln(&on_kr(step("1", "3", "0.5"))), "E_ROOT_MANIFEST");
    assert_eq!(ln(&on_kr(step("1", "3", "1.0"))), "E_CANON_NUMBER");
    assert_eq!(ln(&on_kr(step("1", "3", "1_0"))), "E_CANON_NUMBER");
    assert_eq!(ln(&on_kr(step("0", "18446744073709551616", "1"))), "E_ROOT_MANIFEST");
    // A sum tree of a string (`result/bad-sum-type`).
    let sum_string = Function::new("string").sum_tree().group(Group::regular("k", "integer", "1", "3", "1"));
    assert_eq!(ln(&on_kr(sum_string)), "E_ROOT_MANIFEST");
    // The claim on a computed function (`result/bad-key-set-claim-on-computed`).
    let claim =
        Function::new("integer").sum_tree().group(Group::regular("k", "integer", "1", "3", "1")).all_rows_traced();
    assert_eq!(ln(&on_kr(claim)), "E_ROOT_MANIFEST");
    // A size column that is not an input of the job (`result/bad-size-column-computed`).
    let col = Function::new("integer")
        .sum_tree()
        .group(Group::regular("k", "integer", "1", "3", "1"))
        .size_column("local.invalid/ym", &["k"]);
    assert_eq!(ln(&on_kr(col)), "E_ROOT_MANIFEST");
    // A cell with no place (`result/bad-off-range`, `bad-between-steps`, `bad-missing-argument`).
    let cell_of = |f: &'static str, change: fn(&mut CellIn)| {
        refusal(|mk| {
            base(mk, &|_, x| x, &mut |c| {
                if c.0 == f {
                    change(c)
                }
            })
        })
    };
    assert_eq!(cell_of("local.invalid/kr", |c| c.1[0].1 = string("7")), "E_ROOT_PLACE");
    // (A number between steps is `E_ROOT_PLACE` for a number key such as `pos`: tested above, on the example.)
    assert_eq!(cell_of("local.invalid/kr", |c| c.1.clear()), "E_ROOT_PLACE");
    assert_eq!(cell_of("local.invalid/kr", |c| c.1[0].0 = "j".to_string()), "E_ROOT_PLACE");
    // Two cells for one place: a second leaf has no second place (5.3).
    let twice = refusal(|mk| {
        base(mk, &|_, x| x, &mut |_| {})?;
        mk.cell("local.invalid/kr", &[("k", string("1"))], string("5"), None)
    });
    assert_eq!(twice, "E_ROOT_PLACE");
    // A function the job does not name.
    let stray = refusal(|mk| {
        base(mk, &|_, x| x, &mut |_| {})?;
        mk.cell("local.invalid/nope", &[], string("5"), None)
    });
    assert!(["E_ROOT_MANIFEST", "E_ROOT_PLACE"].contains(&stray.as_str()), "a cell of no function: {stray}");
    // An output that reads a function that is not the job's, a key it has not, a range on a dictionary.
    let out = |reads: Value| {
        refusal(|mk| {
            let v = src("result/no-inputs");
            for e in &v.entries[..2] {
                mk.function(ms(e, "function"), layout(e))?;
            }
            for c in &v.cells {
                mk.cell(&c.0, &as_args(&c.1), c.2.clone(), c.3.clone())?;
            }
            mk.output(object(vec![("output", string("kr")), ("reads", reads), ("role", string("output"))]))
        })
    };
    assert_eq!(out(Value::Array(vec![read("local.invalid/zzz", empty())])), "E_ROOT_MANIFEST");
    assert_eq!(
        out(Value::Array(vec![read("local.invalid/kr", object(vec![("nope", object(vec![("value", string("1"))]))]))])),
        "E_ROOT_MANIFEST"
    );
    assert_eq!(
        out(Value::Array(vec![read("local.invalid/kr", object(vec![("k", object(vec![("value", string("9.5"))]))]))])),
        "E_ROOT_MANIFEST"
    );
    // The job names an output the maker was not given, and the time of signing is before asof
    // (`object/bad-issued-before-asof`).
    let v = src("result/no-inputs");
    let mut mk = Sealer::new(v.job.clone(), FIRST_PARTY, test_key()).part_bits(2);
    base(&mut mk, &|_, x| x, &mut |_| {}).expect("loads");
    assert_eq!(mk.seal("2026-12-03T00:00:00.000000Z").expect_err("before asof").code_str(), "E_TIME_ORDER");
    let mut mk = Sealer::new(v.job.clone(), FIRST_PARTY, test_key()).part_bits(2);
    let nf = 2;
    for e in &v.entries[..nf] {
        mk.function(ms(e, "function"), layout(e)).expect("fn");
    }
    for c in &v.cells {
        mk.cell(&c.0, &as_args(&c.1), c.2.clone(), c.3.clone()).expect("cell");
    }
    assert_eq!(mk.seal("2026-12-05T00:00:00.000000Z").expect_err("no output entry").code_str(), "E_ROOT_MANIFEST");
    // Part bits past 32 (`object/bad-part-bits`).
    let mut mk = Sealer::new(v.job.clone(), FIRST_PARTY, test_key()).part_bits(33);
    let r = base(&mut mk, &|_, x| x, &mut |_| {}).and_then(|()| mk.seal("2026-12-05T00:00:00.000000Z").map(|_| ()));
    assert!(r.is_err(), "part_bits 33 is refused");
}

#[test]
fn inputs_are_checked_as_the_verifier_checks_them() {
    // The input receipts are the vector's, so only the change is wrong.
    let v = src("result/example");
    let run = |change: &dyn Fn(&mut CellIn)| -> String {
        let mut done = false;
        match load(&v, test_key(), 2, &|_, f| f, &mut |cells| {
            for c in cells.iter_mut() {
                if !done && c.0 == "local.invalid/face" {
                    change(c);
                    done = true;
                }
            }
        }) {
            Err(e) => e.code_str().to_string(),
            Ok(mk) => match mk.seal(ms(&v.object, "issued")) {
                Ok(_) => "made".into(),
                Err(e) => e.code_str().to_string(),
            },
        }
    };
    assert_eq!(run(&mut |_| {}), "made");
    // An input cell with no receipt (`result/bad-input-receipt-missing`).
    assert_eq!(run(&|c| c.3 = None), "E_ROOT_PATH");
    // A value that is not the receipt's (`result/bad-input-value-not-receipt`).
    assert_eq!(run(&|c| c.2 = string("1000001")), "E_ROOT_PATH");
    // The maker holds no publisher key document, so it cannot check an input receipt's signature
    // (`result/bad-input-receipt-tampered`): that is the verifier's step 7.
    // A receipt whose asof is after the result's (`result/bad-input-after-asof`) would need a
    // re-signed publisher receipt, which a vector gives and this file does not make: the
    // refusal of an asof of the job before the receipts' is the same rule.
    let mut job = v.job.clone();
    job = with(&job, "asof", string("2026-12-03T00:00:00.000000Z"));
    let later = Src { job, ..src("result/example") };
    let r = load(&later, test_key(), 2, &|_, f| f, &mut |_| {}).and_then(|mk| mk.seal("2026-12-05T00:00:00.000000Z"));
    assert_eq!(r.err().map(|e| e.code_str().to_string()).as_deref(), Some("E_ROOT_INPUT"));
    // A calculation that makes a computed function carry a receipt (receipts are for inputs only).
    let mut other = true;
    let r = load(&v, test_key(), 2, &|_, f| f, &mut |cells| {
        for c in cells.iter_mut() {
            if other && c.0 == "local.invalid/kr" {
                c.3 = Some(Value::Object(vec![]));
                other = false;
            }
        }
    });
    assert_eq!(
        r.err().map(|e| e.code_str().to_string()).as_deref(),
        Some("E_ROOT_PATH"),
        "a computed cell with a receipt"
    );
}

#[test]
fn the_licence_is_inherited_from_the_inputs_or_is_the_first_partys_own() {
    // The example's input receipts are CC-BY-4.0; the maker's licence is theirs (8.4).
    let v = src("result/example");
    let sealed = seal_src(&v, test_key(), 2, &|_, f| f);
    assert_eq!(sealed.object().get("licence").map(s), Some("CC-BY-4.0"));
    let n = src("result/no-inputs");
    let sealed = seal_src(&n, test_key(), 2, &|_, f| f);
    assert_eq!(sealed.object().get("licence").map(s), Some("CC0-1.0"), "no input: the first party's own");
}

// 4. Determinism.

#[test]
fn the_same_cells_in_another_order_give_the_same_root() {
    for id in ["result/example", "result/no-inputs"] {
        let v = src(id);
        let bits = int_text(m(&v.object, "part_bits"));
        let first = {
            let mk = load(&v, test_key(), bits, &|_, f| f, &mut |_| {}).expect("load");
            mk.seal(ms(&v.object, "issued")).expect("seal")
        };
        let orders: [(&str, Order); 4] = [
            ("reversed", &|c| c.reverse()),
            ("rotated", &|c| {
                let n = c.len() / 3;
                c.rotate_left(n);
            }),
            ("interleaved", &|c| {
                let (a, b): (Vec<_>, Vec<_>) = c.iter().cloned().enumerate().partition(|(i, _)| i % 2 == 0);
                *c = b.into_iter().chain(a).map(|(_, x)| x).collect();
            }),
            ("by value", &|c| c.sort_by_key(|x| x.2.to_jcs())),
        ];
        for (name, order) in orders {
            let mk = load(&v, test_key(), bits, &|_, f| f, &mut |c| order(c)).expect("load");
            let again = mk.seal(ms(&v.object, "issued")).expect("seal");
            same(&format!("{id} {name}: object"), again.object(), first.object());
            assert_eq!(again.top_leaves(), first.top_leaves(), "{id} {name}");
            assert_eq!(again.entries(), first.entries(), "{id} {name}");
            assert_eq!(again.id(), first.id(), "{id} {name}");
            for (f, a, _, _) in &v.cells {
                same(
                    &format!("{id} {name}: receipt"),
                    &again.receipt(f, &as_args(a)).expect("r"),
                    &first.receipt(f, &as_args(a)).expect("r"),
                );
            }
        }
    }
}

#[test]
fn the_functions_may_be_given_in_any_order_too() {
    // The job's order is the manifest's, not the order of calls to `function`.
    let v = src("result/no-inputs");
    let nf = 2;
    let mut mk = Sealer::new(v.job.clone(), FIRST_PARTY, vector_key()).part_bits(2).own_licence("CC0-1.0");
    for e in v.entries[..nf].iter().rev() {
        mk.function(ms(e, "function"), layout(e)).expect("fn");
    }
    for c in v.cells.iter().rev() {
        mk.cell(&c.0, &as_args(&c.1), c.2.clone(), c.3.clone()).expect("cell");
    }
    mk.output(v.entries[2].clone()).expect("output");
    let sealed = mk.seal(ms(&v.object, "issued")).expect("seal");
    same("the signed object", sealed.object(), &v.object);
}

// 5. The timing guard, run in the measure job.

#[test]
#[ignore = "timing guard: run in the measure job, in a release build"]
fn a_million_cells_in_two_functions_seal_in_under_a_minute() {
    const HALF: u64 = 500_000;
    let job = object(vec![
        ("arithmetic", string("decimal34")),
        ("asof", string("2026-12-04T00:00:00.000000Z")),
        (
            "functions",
            Value::Array(vec![
                object(vec![
                    ("fn_hash", string(&"7".repeat(64))),
                    ("name", string("local.invalid/big_a")),
                    ("role", string("computed")),
                ]),
                object(vec![
                    ("fn_hash", string(&"8".repeat(64))),
                    ("name", string("local.invalid/big_b")),
                    ("role", string("computed")),
                ]),
            ]),
        ),
        ("inputs_root", string(&to_hex(&h(b"")))),
        ("outputs", Value::Array(vec![string("first")])),
    ]);
    let k = test_key();
    let t = Instant::now();
    let mut mk = Sealer::new(job, FIRST_PARTY, test_key()).part_bits(16).own_licence("CC0-1.0");
    let a = Function::new("integer").sum_tree().group(Group::regular("i", "integer", "1", &HALF.to_string(), "1"));
    let b = Function::new("integer").group(Group::regular("i", "integer", "1", &HALF.to_string(), "1"));
    mk.function("local.invalid/big_a", a).expect("a");
    mk.function("local.invalid/big_b", b).expect("b");
    for i in 1..=HALF {
        let key = [("i", string(&i.to_string()))];
        mk.cell("local.invalid/big_a", &key, string(&(i % 1000).to_string()), None).expect("a cell");
        mk.cell("local.invalid/big_b", &key, string(&(i % 7).to_string()), None).expect("b cell");
    }
    mk.output(object(vec![
        ("output", string("first")),
        (
            "reads",
            Value::Array(vec![read(
                "local.invalid/big_a",
                object(vec![("i", object(vec![("hi", string("10")), ("lo", string("1"))]))]),
            )]),
        ),
        ("role", string("output")),
    ]))
    .expect("output");
    let sealed = mk.seal("2026-12-05T00:00:00.000000Z").expect("seal");
    let took = t.elapsed();
    assert_eq!(sealed.object().get("cells").map(s), Some("1000000"));
    assert!(took.as_secs() < 60, "1,000,000 cells sealed in {took:?}");
    // And it is a root the verifier takes.
    let keys = keys_from(&object(vec![(FIRST_PARTY, doc_of(FIRST_PARTY, &k))]));
    let held = Held::new(sealed.object(), sealed.job(), &keys).with_dictionaries(sealed.dictionaries());
    let r = sealed.receipt("local.invalid/big_b", &[("i", string(&HALF.to_string()))]).expect("receipt");
    roots::verify_receipt(&held, &r).expect("verifies");
}

fn read(function: &str, select: Value) -> Value {
    object(vec![("function", string(function)), ("select", select)])
}

fn empty() -> Value {
    Value::Object(Vec::new())
}
