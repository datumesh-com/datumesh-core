//! Feature `roots`: the vectors of result roots draft 4.3.2 (`tests/roots/draft-4.3.2`), run
//! through `datumesh_core::roots` as `CONTRACT-roots-verifier.md` section 3 maps them. One
//! runner reproduces the reference verifier's 260 checks ("260 checks passed, 0 failed"):
//! one per vector (253), one per hand-written block of section 11 (6), and one that all six
//! were found.
//!
//! Draft 4.3 carries errata E1 to E19 in its text and in its vectors, so nothing is overridden
//! here any more: a vector's `expect` is what the verifier gives, its `cause` included. A
//! must-fail vector without a `cause` must be refused without one (4.2 choice 3).
//!
//! The 4.3 additions run here: the audit's full key set option and the claim's standing
//! (`roots::check_key_set`, `roots::AuditOptions`, `roots::KeySetClaim`; 4.3 choices 1 to 4),
//! the licence read from the input receipts (4.2 choice 1), the draws of E12 to E14 (4.2 choice
//! 2), and the forms of E9, E16, E18 and E19.
//!
//! The counts are written here, not read from the file, so a vector that went missing fails
//! the run. A must-fail vector passes only with exactly its code and cause; a must-pass one
//! only when nothing is refused. A panic is a failed check (the module never panics on any
//! input).
#![cfg(feature = "roots")]

#[path = "roots/support.rs"]
mod support;

use std::panic::{catch_unwind, AssertUnwindSafe};

use datumesh_core::json::Value;
use datumesh_core::roots::{self, CellDraw, Code, Drawn, Held, KeySetClaim, RootResult, SizeDraw, SumTriple};
use datumesh_core::{inherit_licence, receipt_hash, verify, Keys, LicenceReason};
use support::*;

/// The vectors in `vectors.json` (draft 4.3.2: 253).
const VECTORS: usize = 253;
/// Of which must fail, each with its code (161).
const MUST_FAIL: usize = 161;
/// Of which carry `{"verified": true}` (the others compare bytes, hashes or draws): 15, of which
/// four also carry the claim's standing.
const MUST_PASS_VERIFIED: usize = 15;
/// Section 11's hand-written blocks.
const HAND_BLOCKS: usize = 6;
/// One check per vector, one per hand block, and one that all six were found: 253 + 6 + 1 = 260,
/// the reference verifier's count.
const CHECKS: usize = VECTORS + HAND_BLOCKS + 1;

/// Per id prefix: (prefix, vectors, must fail), as section 12's table lists them.
const BY_PREFIX: [(&str, usize, usize); 8] = [
    ("value", 82, 42),
    ("leaf", 8, 1),
    ("node", 1, 0),
    ("tree", 24, 3),
    ("result", 66, 63),
    ("manifest", 14, 14),
    ("object", 32, 29),
    ("audit", 26, 9),
];

type Check = Result<(), String>;

fn ensure(ok: bool, what: impl Into<String>) -> Check {
    if ok {
        Ok(())
    } else {
        Err(what.into())
    }
}

/// A must-fail vector is refused with exactly its code, and with exactly its cause: where the
/// vector has no `cause`, the refusal must report none (4.2 choice 3). A must-pass one is not
/// refused.
fn outcome<T>(got: RootResult<T>, exp: &Value) -> Check {
    match (got, exp.get("verified")) {
        (Ok(_), Some(Value::Bool(true))) => Ok(()),
        (Err(e), Some(Value::Bool(true))) => Err(format!("refused {}: {e}", e.code_str())),
        (Ok(_), _) => Err(format!("not refused, want {}", ms(exp, "code"))),
        (Err(e), _) if e.code_str() == ms(exp, "code") => {
            let want = exp.get("cause").map(s);
            if e.cause_str() == want {
                Ok(())
            } else {
                Err(format!("code {} right, cause {:?} ({e}), want {want:?}", e.code_str(), e.cause_str()))
            }
        }
        (Err(e), _) => Err(format!("got {} ({e}), want {}", e.code_str(), ms(exp, "code"))),
    }
}

/// The audit of 9.6's full key set option: refused with the vector's code, or passed with the
/// vector's `claim` (4.3 choice 4): the standing `not tested`, `tested` or `first party` where
/// the entry carries the claim, and no claim reported where the vector has none.
fn key_set_outcome(got: RootResult<Option<KeySetClaim>>, exp: &Value) -> Check {
    let claim = got.as_ref().ok().copied().flatten();
    outcome(got.map(|_| ()), exp)?;
    if matches!(exp.get("verified"), Some(Value::Bool(true))) {
        let want = exp.get("claim").map(s);
        ensure(claim.map(|c| c.as_str()) == want, format!("claim {:?}, want {want:?}", claim.map(|c| c.as_str())))?;
    }
    Ok(())
}

fn root_err<T>(r: RootResult<T>) -> Result<T, String> {
    r.map_err(|e| format!("refused {}: {e}", e.code_str()))
}

fn held<'a>(inp: &'a Value, keys: &'a Keys) -> Held<'a> {
    let h = Held::new(m(inp, "object"), m(inp, "job"), keys);
    match inp.get("dictionaries") {
        Some(d) => h.with_dictionaries(d),
        None => h,
    }
}

fn triple(t: &Value) -> RootResult<SumTriple> {
    SumTriple::new(hex32(ms(t, "h")), ms(t, "S"), ms(t, "A"))
}

/// `local.invalid/s(i: k) = v`, the sum-tree vectors' leaf, as a triple.
fn s_leaf(k: usize, v: &str) -> RootResult<SumTriple> {
    let args = Value::Array(vec![object(vec![
        ("name", string("i")),
        ("type", string("integer")),
        ("value", string(&k.to_string())),
    ])]);
    SumTriple::leaf(roots::cell_leaf("local.invalid/s", &args, "number", &string(v))?, v)
}

/// The exact sum and absolute sum of `values`, folded through `sum_node` (hashes ignored).
fn exact_sums(values: &[&str]) -> RootResult<(String, String)> {
    let mut acc = SumTriple::new([0; 32], "0", "0")?;
    for v in values {
        let a = v.strip_prefix('-').unwrap_or(v);
        acc = roots::sum_node(&acc, &SumTriple::new([0; 32], v, a)?)?;
    }
    Ok((acc.s(), acc.a()))
}

fn triple_is(t: &SumTriple, want: &Value) -> Check {
    ensure(to_hex(&t.h()) == ms(want, "h"), format!("h {} want {}", to_hex(&t.h()), ms(want, "h")))?;
    ensure(t.s() == ms(want, "S"), format!("S {} want {}", t.s(), ms(want, "S")))?;
    ensure(t.a() == ms(want, "A"), format!("A {} want {}", t.a(), ms(want, "A")))
}

fn dictionary_key(inp: &Value) -> Vec<(&str, &Value)> {
    arr(m(inp, "key")).iter().map(|p| (s(&arr(p)[0]), &arr(p)[1])).collect()
}

/// The cells of `function` in `result/example`, as (index, value), in index order.
fn cells_of<'a>(example: &'a Value, function: &str) -> Vec<(u64, &'a str)> {
    let mut c: Vec<(u64, &str)> = arr(m(m(example, "expect"), "receipts"))
        .iter()
        .filter(|r| ms(r, "function") == function)
        .map(|r| (int(m(r, "index")), ms(r, "value")))
        .collect();
    c.sort();
    c
}

/// A job of the 5.7 form whose last function is `last`: the licence vector's (8.4, E2).
fn licence_job(last: &str) -> Value {
    object(vec![
        ("arithmetic", string("decimal34")),
        ("asof", string("2026-12-04T00:00:00.000000Z")),
        (
            "functions",
            Value::Array(vec![object(vec![
                ("fn_hash", string(&"5".repeat(64))),
                ("name", string(last)),
                ("role", string("computed")),
            ])]),
        ),
        ("inputs_root", string(&to_hex(&h(b"")))),
        ("outputs", Value::Array(vec![])),
    ])
}

/// result/example and result/no-inputs: every receipt verifies, and the whole manifest with
/// the top leaves (9.7).
fn results(inp: &Value, exp: &Value) -> Check {
    let keys = keys_from(m(inp, "key_documents"));
    let held = held(inp, &keys);
    let oid = ms(exp, "object_id");
    let receipts = arr(m(exp, "receipts"));
    for r in receipts {
        let got = root_err(roots::verify_receipt(&held, r))
            .map_err(|e| format!("{} {}: {e}", ms(r, "function"), ms(r, "index")))?;
        ensure(got == oid, format!("receipt gives id {got}"))?;
    }
    let tops: Vec<[u8; 32]> = arr(m(exp, "top_leaves")).iter().map(|t| hex32(s(t))).collect();
    let got = root_err(roots::check_manifest(&held, m(exp, "entries"), Some(&tops)))?;
    ensure(got == oid, "manifest gives another id")?;
    let o = m(inp, "object");
    ensure(ms(o, "root") == ms(exp, "root") && ms(o, "manifest_root") == ms(exp, "manifest_root"), "roots")?;
    for e in arr(m(exp, "entries")) {
        if e.get("tree").and_then(Value::as_str) == Some("sum") {
            let vals: Vec<&str> =
                receipts.iter().filter(|r| ms(r, "function") == ms(e, "function")).map(|r| ms(r, "value")).collect();
            let (sum, abs_sum) = root_err(exact_sums(&vals))?;
            ensure(sum == ms(e, "sum") && abs_sum == ms(e, "abs_sum"), format!("{} sums", ms(e, "function")))?;
        }
    }
    Ok(())
}

fn run(v: &Value, all: &[Value]) -> Check {
    let i = id(v);
    let (inp, exp) = (m(v, "input"), m(v, "expect"));
    let has = |k: &str| inp.get(k).is_some();
    if i.starts_with("value/bad-") || i == "leaf/bad-argument-spelling" {
        let (ty, value) = (ms(inp, "type"), m(inp, "value"));
        return if has("function") {
            outcome(roots::cell_leaf(ms(inp, "function"), m(inp, "args"), ty, value), exp)
        } else {
            outcome(roots::encode_value(ty, value), exp)
        };
    }
    if i == "value/integer-vs-number" {
        let mut got = Vec::new();
        for p in arr(m(inp, "values")) {
            got.push(to_hex(&root_err(roots::encode_value(s(&arr(p)[0]), &arr(p)[1]))?));
        }
        let want: Vec<&str> = arr(m(exp, "bytes")).iter().map(s).collect();
        return ensure(got == want && want[0] != want[1], format!("{got:?}"));
    }
    if i.starts_with("value/") {
        let got = to_hex(&root_err(roots::encode_value(ms(inp, "type"), m(inp, "value")))?);
        return ensure(got == ms(exp, "bytes"), format!("bytes {got}"));
    }
    if i.starts_with("leaf/cell") {
        let got = root_err(roots::cell_leaf(ms(inp, "function"), m(inp, "args"), ms(inp, "type"), m(inp, "value")))?;
        return ensure(to_hex(&got) == ms(exp, "leaf"), format!("leaf {}", to_hex(&got)));
    }
    if i == "leaf/input" {
        let kd = m(inp, "key_document");
        let mut keys = Keys::new();
        keys.insert_response(ms(kd, "host"), 200, Some(&kd.to_jcs()));
        let rc = m(inp, "receipt").to_jcs();
        ensure(verify(&rc, &keys, None, None).ok, "the publisher's receipt verifies")?;
        let rh = receipt_hash(&rc).map_err(|e| e.to_string())?;
        return ensure(to_hex(&roots::input_leaf(&hex32(&rh))) == ms(exp, "leaf"), "input leaf");
    }
    if i == "leaf/dictionary" {
        let got = root_err(roots::dictionary_entry(int(m(inp, "code")) as u32, &dictionary_key(inp)))?;
        return ensure(to_hex(&got) == ms(exp, "leaf"), "dictionary entry");
    }
    if i.starts_with("tree/plain/") {
        let n = int(m(inp, "size"));
        let leaves: Vec<[u8; 32]> = (0..n as u32)
            .map(|k| {
                let mut b = vec![0x00, (k % 256) as u8];
                b.extend_from_slice(&k.to_le_bytes());
                h(&b)
            })
            .collect();
        let root = root_err(roots::mth(&leaves))?;
        ensure(to_hex(&root) == ms(exp, "root"), "root")?;
        for (at, path) in m(exp, "proofs").as_object().unwrap() {
            let at: u64 = at.parse().unwrap();
            let path: Vec<[u8; 32]> = arr(path).iter().map(|x| hex32(s(x))).collect();
            let got = root_err(roots::walk_plain(at, n, leaves[at as usize], &path))?;
            ensure(got == root, format!("proof {at}"))?;
        }
        return Ok(());
    }
    if i.starts_with("tree/sum/") && exp.get("proofs").is_some() {
        let vals: Vec<&str> = arr(m(inp, "values")).iter().map(s).collect();
        let n = vals.len() as u64;
        let root = m(exp, "root");
        for (at, path) in m(exp, "proofs").as_object().unwrap() {
            let at: usize = at.parse().unwrap();
            let path: Vec<SumTriple> = root_err(arr(path).iter().map(triple).collect::<RootResult<_>>())?;
            let got = root_err(roots::walk_sum(at as u64, n, root_err(s_leaf(at, vals[at]))?, &path))?;
            triple_is(&got, root).map_err(|e| format!("proof {at}: {e}"))?;
        }
        let (sum, _) = root_err(exact_sums(&vals))?;
        return ensure(sum == ms(root, "S"), format!("exact sum {sum}"));
    }
    if i == "tree/sum/exp-past-i8" || i == "tree/sum/34-digits" {
        let vals: Vec<&str> = arr(m(inp, "values")).iter().map(s).collect();
        let ns: Vec<SumTriple> =
            root_err(vals.iter().enumerate().map(|(k, x)| s_leaf(k, x)).collect::<RootResult<_>>())?;
        let t = if ns.len() == 2 {
            root_err(roots::sum_node(&ns[0], &ns[1]))?
        } else {
            root_err(roots::sum_node(&root_err(roots::sum_node(&ns[0], &ns[1]))?, &ns[2]))?
        };
        let root = m(exp, "root");
        ensure(to_hex(&t.h()) == ms(root, "h") && t.s() == ms(root, "S"), format!("h {} S {}", to_hex(&t.h()), t.s()))?;
        if let Some(sb) = exp.get("S_bytes") {
            let got = to_hex(&root_err(roots::encode_number_exact(&t.s()))?);
            let b = hex(s(sb));
            let e = i16::from_le_bytes([b[b.len() - 2], b[b.len() - 1]]);
            ensure(got == s(sb) && b[0] == 0x02 && e == 128, format!("S bytes {got}"))?;
        }
        return Ok(());
    }
    if i == "node/sum" {
        let t = root_err(roots::sum_node(&root_err(triple(m(inp, "left")))?, &root_err(triple(m(inp, "right")))?))?;
        return ensure(to_hex(&t.h()) == ms(exp, "h"), "h");
    }
    if i.starts_with("tree/sum/") && has("left") && has("right") {
        // tree/sum/bad-A-below-S, tree/sum/bad-combine-past-300 (must fail), and
        // tree/sum/300-characters (a combine to exactly 300 characters, accepted: E9).
        let l = root_err(triple(m(inp, "left")))?;
        let r = root_err(triple(m(inp, "right")))?;
        let got = roots::sum_node(&l, &r);
        if matches!(exp.get("verified"), Some(Value::Bool(false))) {
            return outcome(got, exp);
        }
        let t = root_err(got)?;
        ensure(t.s().len() == 300 || i != "tree/sum/300-characters", "S has 300 characters")?;
        return triple_is(&t, exp);
    }
    if i == "tree/bad-empty" {
        ensure(int(m(inp, "size")) == 0, "size 0")?;
        return outcome(roots::mth(&[]), exp);
    }
    if i == "result/example" || i == "result/no-inputs" {
        results(inp, exp)?;
        if i == "result/no-inputs" {
            ensure(
                ms(m(inp, "object"), "inputs_root") == to_hex(&h(b"")),
                "inputs_root is SHA-256 of the empty string",
            )?;
        }
        return ensure(arr(m(exp, "receipts")).len() == if i == "result/example" { 57 } else { 11 }, "receipt count");
    }
    if (i.starts_with("result/") || i.starts_with("object/")) && has("receipt") {
        let keys = keys_from(m(inp, "key_documents"));
        return outcome(roots::verify_receipt(&held(inp, &keys), m(inp, "receipt")), exp);
    }
    if (i.starts_with("object/") || i.starts_with("manifest/")) && has("entries") {
        let keys = keys_from(m(inp, "key_documents"));
        return outcome(roots::check_manifest(&held(inp, &keys), m(inp, "entries"), None), exp);
    }
    if i.starts_with("object/") && has("objects") {
        let keys = keys_from(m(inp, "key_documents"));
        let objs: Vec<&Value> = arr(m(inp, "objects")).iter().collect();
        return outcome(roots::check_one_job(&objs, &keys), exp);
    }
    if i.starts_with("object/") && has("input_receipts") {
        // 4.2 choice 1: the licence is recomputed from the input receipts' licences, with the
        // declarations in the key document of the last function's namespace host (E6), as of
        // the object's `issued`. The first party's own licence is CC0-1.0; it decides nothing
        // while an input is restricted.
        let keys = keys_from(m(inp, "key_documents"));
        let o = m(inp, "object");
        let lic: std::collections::BTreeSet<&str> =
            arr(m(inp, "input_receipts")).iter().map(|r| ms(r, "licence")).collect();
        let lic: Vec<&str> = lic.into_iter().collect();
        let got = roots::result_licence(m(inp, "job"), &lic, &keys, ms(o, "issued"), "CC0-1.0");
        if let (Ok(l), Some(want)) = (&got, exp.get("licence")) {
            ensure(l == s(want) && ms(o, "licence") == s(want), format!("licence {l}, object {}", ms(o, "licence")))?;
        }
        return outcome(got, exp);
    }
    if i == "object/bad-licence-restricted-conflict" {
        let lic: Vec<&str> = arr(m(inp, "licences")).iter().map(s).collect();
        let issued = "2026-12-05T00:00:00.000000Z";
        let core = inherit_licence(lic.iter(), None, "local.invalid/ym", issued, "CC0-1.0");
        ensure(
            core.licence.is_none() && core.reason == LicenceReason::RestrictedConflict,
            "core gives restricted_conflict",
        )?;
        // E6: the declarations are read from the key document of the host of the last
        // function's namespace, through `Keys`. Two different restricted licences are refused
        // whatever is declared, so no document is needed, and none is held.
        return outcome(
            roots::result_licence(&licence_job("local.invalid/ym"), &lic, &Keys::new(), issued, "CC0-1.0"),
            exp,
        );
    }
    if i.starts_with("result/") && has("entry") && has("part_bits") {
        // result/bad-size-product-overflow (E19): the product of the widths, 5.3.
        return outcome(roots::check_entry(m(inp, "entry"), int(m(inp, "part_bits")) as u32), exp);
    }
    if i.starts_with("result/bad-range-") {
        return outcome(roots::check_group(m(inp, "group")), exp);
    }
    if i.starts_with("manifest/") {
        return if has("entry") {
            outcome(roots::check_entry(m(inp, "entry"), int(m(inp, "part_bits")) as u32), exp)
        } else if has("output") {
            outcome(roots::check_output(m(inp, "output")), exp)
        } else if has("job") {
            outcome(roots::check_job(m(inp, "job")), exp)
        } else {
            outcome(roots::check_dictionary(m(inp, "group"), m(inp, "dictionary")), exp)
        };
    }
    if has("publisher_keys") {
        // The ten vectors of 4.3.2's M4. The option is the audit's, default off; the claim's
        // member is `roots::WHOLE_KEY_SET_MEMBER`, in the entry as the vector gives it.
        let on = matches!(m(m(inp, "options"), "full_key_set"), Value::Bool(true));
        let options = roots::AuditOptions::default().with_full_key_set(on);
        let got = roots::check_key_set(
            m(inp, "entry"),
            m(inp, "dictionaries"),
            m(inp, "publisher_keys"),
            ms(inp, "publisher"),
            ms(inp, "first_party"),
            &options,
        );
        return key_set_outcome(got, exp);
    }
    if i == "audit/sums" || i == "audit/bad-sums" || i == "audit/bad-sums-minus-zero" {
        let keys = keys_from(m(inp, "key_documents"));
        return outcome(roots::check_sums(&held(inp, &keys), m(inp, "function")), exp);
    }
    if i.starts_with("audit/bad-size-") {
        let keys = keys_from(m(inp, "key_documents"));
        return outcome(roots::check_size_column(&held(inp, &keys), m(inp, "function"), m(inp, "size_column")), exp);
    }
    if i == "audit/inputs-declared" || i == "audit/bad-stored-as-computed" {
        let keys = keys_from(m(inp, "key_documents"));
        return outcome(roots::check_inputs(&held(inp, &keys), m(inp, "stored_reads")), exp);
    }
    if i == "audit/dictionary-from" || i == "audit/bad-dictionary-incomplete" {
        return outcome(
            roots::check_dictionary_source(m(inp, "group"), m(inp, "dictionary"), m(inp, "input_cells")),
            exp,
        );
    }
    if i == "audit/draw-by-value-all-zero" || i == "audit/draw-by-value-zeros-between" {
        return zero_draws(i, inp, exp);
    }
    if i.starts_with("audit/") {
        let example = by_id(all, "result/example");
        let oid_hex = ms(m(example, "expect"), "object_id");
        let oid = hex32(oid_hex);
        if i == "audit/bound" {
            for a in arr(m(inp, "alpha")).iter().map(s) {
                for x in arr(m(inp, "s")).iter().map(s) {
                    let got = roots::draws_needed(a.parse().unwrap(), x.parse().unwrap());
                    let want = int(m(m(exp, "draws_needed"), &format!("{a}/{x}")));
                    ensure(got == want, format!("{a}/{x}: {got}, want {want}"))?;
                }
            }
            return Ok(());
        }
        let nonce = hex32(ms(inp, "nonce"));
        ensure(ms(inp, "object_id") == oid_hex, "the draw is over result/example's object")?;
        let n = int(m(inp, "n"));
        let kind = ms(inp, "kind");
        if i == "audit/draw-by-cell" {
            // E14: the draw's result is its indices and its `tries`, and both are checked.
            let got = roots::draw_by_cell(&nonce, &oid, kind, int(m(inp, "size")), n)
                .ok_or_else(|| "no draw (n >= size)".to_string())?;
            let want: Vec<u64> = arr(m(exp, "indices")).iter().map(int).collect();
            ensure(got.indices == want, format!("{:?}", got.indices))?;
            return ensure(got.tries == int(m(exp, "tries")), format!("tries {}", got.tries));
        }
        if i == "audit/draw-by-cell-n-equals-size" {
            // E14, 4.2 choice 2: n = size_f is not a draw, and carries no code: the auditor
            // checks every cell.
            ensure(n == int(m(inp, "size")), "n equals size")?;
            ensure(
                matches!(exp.get("draw"), Some(Value::Bool(false)))
                    && matches!(exp.get("check_every_cell"), Some(Value::Bool(true))),
                "the vector's expectation",
            )?;
            return ensure(
                roots::draw_by_cell(&nonce, &oid, kind, int(m(inp, "size")), n).is_none(),
                "n = size is not a draw",
            );
        }
        let keys = keys_from(m(inp, "key_documents"));
        ensure(ms(m(inp, "object"), "root") == ms(m(m(example, "input"), "object"), "root"), "result/example's root")?;
        if i == "audit/draw-by-value" {
            root_err(roots::check_sums(&held(inp, &keys), m(inp, "function")))?;
            let got = root_err(roots::draw_by_value(&nonce, &oid, kind, &cells_of(example, kind), n))?;
            let want: Vec<u64> = arr(m(exp, "indices")).iter().map(int).collect();
            return ensure(got == Drawn::Weighted(want), format!("{got:?}"));
        }
        if i == "audit/draw-by-size" {
            root_err(roots::check_size_column(&held(inp, &keys), m(inp, "function"), m(inp, "size_column")))?;
            let (fe, se) = (m(m(inp, "function"), "entry"), m(m(inp, "size_column"), "entry"));
            ensure(ms(fe, "function") == kind, "kind is the function's name")?;
            let got = root_err(roots::draw_by_size(&nonce, &oid, fe, se, &cells_of(example, ms(se, "function")), n))?;
            let want: Vec<SizeDraw> = arr(m(exp, "draws"))
                .iter()
                .map(|d| SizeDraw {
                    size_index: int(m(d, "size_index")),
                    other_code: int(m(d, "other_code")),
                    index: int(m(d, "index")),
                })
                .collect();
            return ensure(got == Drawn::Weighted(want), format!("{got:?}"));
        }
    }
    Err(format!("{i}: no check written"))
}

/// `audit/draw-by-value-all-zero` and `audit/draw-by-value-zeros-between` (E12, E13; 4.2 choices
/// 2 and 6). Both are over a small result of their own, whose id is the vector's `object_id`.
/// Step 0 passes first. All zero: `A_f` is 0, so there is no value draw and the answer is 9.2's
/// draw by cell with the same `n`, which says so (`by: cell`, with `tries`). Zeros between: every
/// cell's receipt is checked (9.1) before the draw, which is the walk's and equals the running
/// total of |v| (no zero cell is drawn).
fn zero_draws(i: &str, inp: &Value, exp: &Value) -> Check {
    let keys = keys_from(m(inp, "key_documents"));
    let id = root_err(roots::check_object(m(inp, "object"), &keys))?;
    ensure(id == ms(inp, "object_id"), "the object's id is the vector's")?;
    root_err(roots::check_sums(&held(inp, &keys), m(inp, "function")))?;
    let (nonce, oid) = (hex32(ms(inp, "nonce")), hex32(ms(inp, "object_id")));
    let (kind, n) = (ms(inp, "kind"), int(m(inp, "n")));
    let want: Vec<u64> = arr(m(exp, "indices")).iter().map(int).collect();
    if i == "audit/draw-by-value-all-zero" {
        ensure(m(exp, "by").as_str() == Some("cell"), "the vector says the draw is by cell")?;
        let size = int(m(m(m(inp, "function"), "entry"), "size"));
        let cells: Vec<(u64, &str)> = (0..size).map(|k| (k, "0")).collect();
        let got = root_err(roots::draw_by_value(&nonce, &oid, kind, &cells, n))?;
        let want = Drawn::ByCell(Some(CellDraw { indices: want, tries: int(m(exp, "tries")) }));
        return ensure(got == want, format!("{got:?}"));
    }
    let receipts = arr(m(inp, "receipts"));
    for r in receipts {
        root_err(roots::verify_receipt(&held(inp, &keys), r))
            .map_err(|e| format!("receipt {}: {e}", ms(r, "index")))?;
    }
    let mut cells: Vec<(u64, &str)> = receipts.iter().map(|r| (int(m(r, "index")), ms(r, "value"))).collect();
    cells.sort();
    let got = root_err(roots::draw_by_value(&nonce, &oid, kind, &cells, n))?;
    ensure(got == Drawn::Weighted(want), format!("{got:?}"))
}

/// The module's own hash for a hand-written block's vector, from the vector's input alone.
fn own_hash(k: &str, all: &[Value]) -> Result<[u8; 32], String> {
    let inp = m(by_id(all, k), "input");
    if k.starts_with("leaf/cell") {
        return root_err(roots::cell_leaf(ms(inp, "function"), m(inp, "args"), ms(inp, "type"), m(inp, "value")));
    }
    if k == "leaf/input" {
        let rh = receipt_hash(&m(inp, "receipt").to_jcs()).map_err(|e| e.to_string())?;
        return Ok(roots::input_leaf(&hex32(&rh)));
    }
    if k == "leaf/dictionary" {
        return root_err(roots::dictionary_entry(int(m(inp, "code")) as u32, &dictionary_key(inp)));
    }
    if k == "node/sum" {
        let l = root_err(triple(m(inp, "left")))?;
        let r = root_err(triple(m(inp, "right")))?;
        return Ok(root_err(roots::sum_node(&l, &r))?.h());
    }
    Err(format!("{k}: no hand block expected"))
}

fn guarded(f: impl FnOnce() -> Check) -> Check {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| Err("panicked".into()))
}

#[test]
fn the_260_checks_of_draft_4_3_2() {
    let all = vectors();
    assert_eq!(all.len(), VECTORS, "vectors in vectors.json");
    let verified = |v: &Value, b: bool| matches!(m(v, "expect").get("verified"), Some(Value::Bool(x)) if *x == b);
    assert_eq!(all.iter().filter(|v| verified(v, false)).count(), MUST_FAIL, "must-fail vectors");
    assert_eq!(
        all.iter().filter(|v| verified(v, true)).count(),
        MUST_PASS_VERIFIED,
        "must-pass vectors with verified: true"
    );
    for (prefix, n, fail) in BY_PREFIX {
        let of: Vec<&Value> = all.iter().filter(|v| id(v).split('/').next() == Some(prefix)).collect();
        assert_eq!((of.len(), of.iter().filter(|v| verified(v, false)).count()), (n, fail), "{prefix}/*");
    }
    for v in all.iter().filter(|v| verified(v, false)) {
        let code = ms(m(v, "expect"), "code");
        assert!(Code::from_code(code).is_some_and(|c| c.as_str() == code), "{}: {code} is a code of section 13", id(v));
    }

    let mut passed = 0usize;
    let mut failed: Vec<String> = Vec::new();
    let mut tally = |name: String, r: Check| match r {
        Ok(()) => passed += 1,
        Err(e) => failed.push(format!("{name}: {e}")),
    };
    for v in &all {
        tally(id(v).to_string(), guarded(|| run(v, &all)));
    }
    let blocks = hand_blocks();
    for (k, hx) in &blocks {
        let r = guarded(|| {
            let mine = own_hash(k, &all)?;
            ensure(h(&hex(hx)) == mine, format!("SHA-256 of the block is not {}", to_hex(&mine)))
        });
        tally(format!("hand {k}"), r);
    }
    tally(
        "hand: six blocks in the text".into(),
        ensure(blocks.len() == HAND_BLOCKS, format!("{} blocks", blocks.len())),
    );

    assert!(failed.is_empty(), "{} of {CHECKS} checks failed:\n{}", failed.len(), failed.join("\n"));
    assert_eq!(passed, CHECKS, "checks passed");
}

#[test]
fn codes_of_section_13() {
    let root = [
        "E_ROOT_TIME",
        "E_ROOT_MANIFEST",
        "E_ROOT_PLACE",
        "E_ROOT_DICT",
        "E_ROOT_PATH",
        "E_ROOT_SUM",
        "E_ROOT_INPUT",
        "E_ROOT_JOB",
        "E_ROOT_LICENCE",
    ];
    let got: Vec<&str> = Code::ROOT.iter().map(|c| c.as_str()).collect();
    assert_eq!(got, root);
    for c in root {
        assert_eq!(Code::from_code(c).map(|x| x.as_str()), Some(c));
    }
    for c in datumesh_core::ErrorCode::ALL {
        assert_eq!(Code::from_code(c.as_str()), Some(Code::Spec(*c)));
    }
    assert_eq!(Code::from_code("E_ROOT_NOPE"), None);
    let e: roots::RootError = datumesh_core::Error::new(datumesh_core::ErrorCode::CanonNumber, "$", "x").into();
    assert_eq!((e.code(), e.code_str()), (Code::Spec(datumesh_core::ErrorCode::CanonNumber), "E_CANON_NUMBER"));
    assert_eq!(roots::VERSION, "datumesh-result-roots/4.3.2");
    assert_eq!((roots::LARGEST_DICTIONARY, roots::LARGEST_DICTIONARY_BYTES), (65_536, 1_048_576));
}

/// What draft 4.2 changed in vectors the verifier already ran (E7, E18), and where a `cause`
/// appears: in exactly the three vectors of E7 and E11 (4.2 choice 3), each a code of section 13
/// or SPEC's.
#[test]
fn what_4_2_changed_in_the_vectors() {
    let all = vectors();
    let expect = |id: &str| {
        let e = m(by_id(&all, id), "expect");
        (ms(e, "code"), e.get("cause").map(s))
    };
    assert_eq!(expect("result/bad-input-receipt-tampered"), ("E_ROOT_INPUT", Some("E_SIGNATURE")), "E7");
    assert_eq!(expect("result/bad-step-json-number"), ("E_CANON_TYPE", None), "E18");
    let with_cause: Vec<&str> = all.iter().filter(|v| m(v, "expect").get("cause").is_some()).map(id).collect();
    assert_eq!(
        with_cause,
        [
            "result/bad-input-receipt-tampered",
            "result/bad-input-key-document-missing",
            "result/bad-input-receipt-time-order"
        ]
    );
    for v in &all {
        if let Some(c) = m(v, "expect").get("cause") {
            assert!(Code::from_code(s(c)).is_some(), "{}: cause {} is a code", id(v), s(c));
            assert_eq!(ms(m(v, "expect"), "code"), "E_ROOT_INPUT", "{}: only E_ROOT_INPUT has a cause", id(v));
        }
    }
}

// ------------------------------------------------------------------ the errata's vectors
//
// Draft 4.2 added the vectors the errata E5-E19 ask for, and 4.3 kept them. Each test below runs
// one through the same runner, by name, so a failure says which erratum it is. (Until 4.3 they
// were ignored, waiting.) `roots_errata.rs` tests the same rules on inputs it builds itself.

fn next_draft(id: &str) {
    let all = vectors();
    let v = by_id(&all, id);
    if let Err(e) = guarded(|| run(v, &all)) {
        panic!("{id}: {e}");
    }
}

macro_rules! vector_of_the_errata {
    ($($name:ident: $id:literal, $entry:literal;)*) => {$(
        #[doc = concat!("Errata ", $entry, ": vector `", $id, "`.")]
        #[test]
        fn $name() {
            next_draft($id);
        }
    )*};
}

vector_of_the_errata! {
    e6_licence_declared_by_namespace_host: "object/licence-declared-by-namespace-host", "E6";
    e6_bad_licence_declared_by_first_party_only: "object/bad-licence-declared-by-first-party-only", "E6";
    e7_bad_input_key_document_missing: "result/bad-input-key-document-missing", "E7, E11";
    e7_bad_input_receipt_time_order: "result/bad-input-receipt-time-order", "E7";
    e8_bad_signed_id_hex: "object/bad-signed-id-hex", "E8";
    e9_bad_sum_too_long: "object/bad-sum-too-long", "E9";
    e9_bad_path_s_too_long: "result/bad-path-S-too-long", "E9";
    e9_sum_of_300_characters: "tree/sum/300-characters", "E9";
    e9_bad_combine_past_300: "tree/sum/bad-combine-past-300", "E9";
    e10_bad_revoked_far_future: "object/bad-revoked-far-future", "E10";
    e11_bad_key_document_missing: "object/bad-key-document-missing", "E11";
    e12_draw_by_value_all_zero: "audit/draw-by-value-all-zero", "E12";
    e13_draw_by_value_zeros_between: "audit/draw-by-value-zeros-between", "E13";
    e14_draw_by_cell_n_equals_size: "audit/draw-by-cell-n-equals-size", "E14";
    e15_bad_select_on_no_arguments: "manifest/bad-select-on-no-arguments", "E15";
    e16_bad_path_minus_zero: "result/bad-path-minus-zero", "E16";
    e16_bad_sums_minus_zero: "audit/bad-sums-minus-zero", "E16";
}

/// Errata E8 and E10: the four time-token vectors 8.5 promises, with the imprint as E8 states it
/// (SHA-256 of the id's 32 bytes, never of its hex). Draft 4.3 has none (REPORT-draft4.2.md: "not
/// in 4.2", a later draft), so this one still waits.
#[test]
#[ignore = "waits for draft vector object/*token* (the four time-token vectors of 8.5)"]
fn e8_e10_time_token_vectors() {
    let all = vectors();
    let tokens: Vec<&Value> = all.iter().filter(|v| id(v).starts_with("object/") && id(v).contains("token")).collect();
    assert!(tokens.len() >= 2 + 4, "the two interim vectors and the four token vectors");
    for v in tokens {
        if let Err(e) = guarded(|| run(v, &all)) {
            panic!("{}: {e}", id(v));
        }
    }
}
