//! One cell's receipt (9.1) and the whole manifest (9.7).

use super::form::{
    check_output, check_reads, count, declared_keys, dictionary_entries, dictionary_group, entry_widths, groups_of,
    is_regular, manifest, radix, regular_group,
};
use super::num::Dec;
use super::object::check_object;
use super::tree::{mth, plain_node, sum_node, walk, SumTriple};
use super::value::{cell_leaf, check_value, decimal_of, input_leaf, TYPES};
use super::{fail, Code, Held, RootError, RootResult};
use crate::json::Value;
use crate::lexical::to_hex;
use crate::{receipt_hash, sha256, verify, ErrorCode};

fn st<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn num(v: &Value, k: &str) -> u64 {
    st(v, k).parse().unwrap_or(0)
}

fn path_err<T>(detail: &str) -> RootResult<T> {
    fail(Code::RootPath, detail)
}

/// `v` is an object with every member of `req`, and none outside `req` and `opt`.
fn has_members(v: &Value, req: &[&str], opt: &[&str]) -> bool {
    v.as_object().is_some_and(|ms| {
        ms.iter().all(|(k, _)| req.contains(&k.as_str()) || opt.contains(&k.as_str()))
            && req.iter().all(|k| v.get(k).is_some())
    })
}

/// What steps 0 and 1 of 9.1 give: the id and `part_bits`.
pub(super) fn object_and_job(held: &Held) -> RootResult<(String, u32)> {
    let (o, j) = (held.object, held.job);
    let oid = check_object(o, held.keys)?;
    super::form::check_job(j)?;
    if to_hex(&sha256(&j.to_jcs())) != st(o, "job") {
        return manifest("SHA-256 of the job's JCS is not the object's job");
    }
    if ["asof", "arithmetic", "inputs_root"].iter().any(|k| st(j, k) != st(o, k)) {
        return manifest("the job's asof, arithmetic or inputs_root is not the object's");
    }
    let has_input = functions(j).iter().any(|f| st(f, "role") == "input");
    if !has_input && st(j, "inputs_root") != to_hex(&sha256(b"")) {
        return manifest("no input functions, and inputs_root is not SHA-256 of the empty string");
    }
    Ok((oid, num(o, "part_bits") as u32))
}

fn functions(job: &Value) -> &[Value] {
    match job.get("functions") {
        Some(Value::Array(f)) => f,
        _ => &[],
    }
}

fn hex_path(v: &Value, what: &str) -> Result<Vec<[u8; 32]>, RootError> {
    let Value::Array(list) = v else {
        return path_err(what);
    };
    list.iter()
        .map(|x| match x {
            Value::String(s) if lexical_hex64(s) => Ok(hex32(s)),
            _ => path_err(what),
        })
        .collect()
}

fn lexical_hex64(s: &str) -> bool {
    crate::lexical::check_hex(s, 64, "$").is_ok()
}

pub(super) fn hex32(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = s.get(2 * i..2 * i + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(0);
    }
    out
}

/// 9.1 steps 2 to 4: the entry's form, its place in the job, and its manifest path. Returns the
/// entry hash and the groups' widths.
pub(super) fn entry_at(
    held: &Held,
    part_bits: u32,
    entry: &Value,
    entry_index: &Value,
    manifest_path: &Value,
) -> RootResult<([u8; 32], Vec<u64>)> {
    let widths = entry_widths(entry, part_bits)?;
    let i = count(entry_index, 0, None, Code::RootManifest)?;
    let fs = functions(held.job);
    let Some(jf) = usize::try_from(i).ok().and_then(|i| fs.get(i)) else {
        return manifest("entry_index is not a function of the job");
    };
    if st(jf, "name") != st(entry, "function")
        || st(jf, "fn_hash") != st(entry, "fn_hash")
        || st(jf, "role") != st(entry, "role")
    {
        return manifest("the job's function at entry_index is not the entry's");
    }
    check_sources(held.job, entry)?;
    let Ok(path) = hex_path(manifest_path, "manifest path") else {
        return manifest("the manifest path is a list of hashes");
    };
    let eh = entry_hash(entry);
    match walk(i, num(held.object, "entries"), eh, &path, |l, r| Ok(plain_node(l, r))) {
        Ok(top) if to_hex(&top) == st(held.object, "manifest_root") => Ok((eh, widths)),
        _ => manifest("the manifest path does not reach manifest_root"),
    }
}

/// 5.4: an entry's hash, `SHA-256(0x06 ‖ JCS(entry))`.
pub(super) fn entry_hash(entry: &Value) -> [u8; 32] {
    let mut b = vec![0x06];
    b.extend(entry.to_jcs());
    sha256(&b)
}

/// 6.3: a plain part's top leaf, `SHA-256(0x05 ‖ entry hash ‖ u32le j ‖ h)`.
pub(super) fn plain_top_leaf(eh: &[u8; 32], j: u32, h: &[u8; 32]) -> [u8; 32] {
    let mut b = vec![0x05];
    b.extend(eh);
    b.extend(j.to_le_bytes());
    b.extend(h);
    sha256(&b)
}

/// Each dictionary's `from` and the `size_column` name inputs of the job.
pub(super) fn check_sources(job: &Value, entry: &Value) -> RootResult<()> {
    let is_input = |n: &str| functions(job).iter().any(|f| st(f, "name") == n && st(f, "role") == "input");
    for g in groups_of(entry) {
        if let Some(d) = g.get("dictionary") {
            if !is_input(d.get("from").map_or("", |f| st(f, "function"))) {
                return manifest("a dictionary's from is not an input of the job");
            }
        }
    }
    if entry.get("size_column").is_some() && !is_input(st(entry, "size_column")) {
        return manifest("the size column is not an input of the job");
    }
    Ok(())
}

/// The codes of the arguments in each group, in group order (5.1, 5.2, 9.1 step 5).
pub(super) fn key_codes(
    held: &Held,
    known: Option<&Known>,
    entry: &Value,
    args: &[(&str, &str, &Value)],
) -> RootResult<Vec<u64>> {
    let mut declared = declared_keys(entry);
    declared.sort();
    let mut given: Vec<(String, String)> = args.iter().map(|(n, t, _)| (n.to_string(), t.to_string())).collect();
    given.sort();
    if declared != given || given.windows(2).any(|w| w[0].0 == w[1].0) {
        return fail(Code::RootPlace, "the arguments are not exactly the entry's keys with their types");
    }
    let value_of = |k: &str| args.iter().find(|(n, _, _)| *n == k).map(|(_, _, v)| *v);
    let mut codes = Vec::new();
    for g in groups_of(entry) {
        if is_regular(g) {
            let reg = regular_group(g)?;
            let key = match g.get("keys") {
                Some(Value::Array(k)) => k.first().and_then(Value::as_str).unwrap_or(""),
                _ => "",
            };
            let a = value_of(key).and_then(Value::as_str).unwrap_or("");
            match reg.code_of(a)? {
                Some(c) => codes.push(c),
                None => return fail(Code::RootPlace, "the argument is off its range"),
            }
        } else {
            let root = g.get("dictionary").map_or("", |d| st(d, "root"));
            let Some(list) = held.dictionaries.and_then(|d| d.get(root)) else {
                return fail(Code::RootDict, "the dictionary is not supplied");
            };
            let entries = match known {
                // Checked the first time a receipt names this dictionary with these types; the
                // result, the error too, is kept.
                Some(k) => {
                    let d = dictionary_group(g)?;
                    let key = (root.to_string(), d.types.iter().map(|t| t.to_string()).collect(), d.entries);
                    let kept = k.lock().unwrap_or_else(|p| p.into_inner()).get(&key).cloned();
                    let r = match kept {
                        Some(r) => r,
                        None => {
                            let r = dictionary_entries(g, list).map(|_| ());
                            k.lock().unwrap_or_else(|p| p.into_inner()).insert(key, r.clone());
                            r
                        }
                    };
                    r?;
                    match list {
                        Value::Array(l) => l.as_slice(),
                        _ => &[],
                    }
                }
                None => dictionary_entries(g, list)?,
            };
            let want: Vec<&Value> = match g.get("keys") {
                Some(Value::Array(k)) => k.iter().filter_map(Value::as_str).filter_map(value_of).collect(),
                _ => Vec::new(),
            };
            let at = entries.iter().position(|e| match e {
                Value::Array(vs) => vs.iter().eq(want.iter().copied()),
                _ => false,
            });
            match at {
                Some(c) => codes.push(c as u64),
                None => return fail(Code::RootPlace, "the key is not in the dictionary"),
            }
        }
    }
    Ok(codes)
}

fn arg_list(r: &Value) -> RootResult<Vec<(&str, &str, &Value)>> {
    let Some(Value::Array(args)) = r.get("args") else {
        return path_err("args is a list");
    };
    args.iter()
        .map(|a| {
            if !has_members(a, &["name", "type", "value"], &[]) {
                return path_err("an argument is {name, type, value}");
            }
            match (a.get("name").and_then(Value::as_str), a.get("type").and_then(Value::as_str), a.get("value")) {
                (Some(n), Some(t), Some(v)) => Ok((n, t, v)),
                _ => path_err("an argument is {name, type, value}"),
            }
        })
        .collect()
}

/// 9.1 step 7: the input cell's publisher's receipt, and the leaf it gives.
fn input_receipt(held: &Held, entry: &Value, r: &Value, args: &[(&str, &str, &Value)]) -> RootResult<[u8; 32]> {
    let Some(rc) = r.get("receipt").filter(|rc| rc.get("computed_by").and_then(Value::as_str).is_some()) else {
        return path_err("an input cell needs its publisher's receipt");
    };
    let jcs = rc.to_jcs();
    let verdict = verify(&jcs, held.keys, None, None);
    if !verdict.ok {
        let cause = verdict.code.unwrap_or(ErrorCode::Signature);
        return Err(RootError::new(
            Code::RootInput,
            "",
            format!("the input's receipt fails SPEC 10.1: {}", cause.as_str()),
        )
        .caused_by(Code::Spec(cause)));
    }
    input_cell(entry, r, args, rc, &jcs, st(held.object, "asof"), Some(st(held.object, "issued")))
}

/// 9.1 step 7 after the publisher's signature: the receipt `rc` (whose JCS is `jcs`) is not a
/// withdrawal, is of the entry's function and version, is the cell `r` (its `type` and `value`)
/// at `args`, and is not after `asof` (nor after `issued`, when that is known). The maker, which
/// holds no publisher key document, runs exactly this. Gives the input leaf.
pub(super) fn input_cell(
    entry: &Value,
    r: &Value,
    args: &[(&str, &str, &Value)],
    rc: &Value,
    jcs: &[u8],
    asof: &str,
    issued: Option<&str>,
) -> RootResult<[u8; 32]> {
    if rc.get("withdrawn").is_some() {
        return path_err("an input's receipt is a withdrawal");
    }
    let cell = rc.get("cell").unwrap_or(&Value::Null);
    if format!("{}/{}", st(cell, "ns"), st(cell, "fn")) != st(entry, "function")
        || st(cell, "fn_hash") != st(entry, "fn_hash")
    {
        return fail(Code::RootInput, "the input's receipt is of another function or version");
    }
    let cargs = cell.get("args").and_then(Value::as_object).unwrap_or(&[]);
    let same_args = cargs.len() == args.len()
        && args.iter().all(|(n, t, v)| {
            cell.get("args").and_then(|a| a.get(n)).is_some_and(|c| {
                has_members(c, &["type", "value"], &[])
                    && c.get("type").and_then(Value::as_str) == Some(t)
                    && c.get("value") == Some(v)
            })
        });
    if rc.get("value") != r.get("value") || rc.get("type") != r.get("type") || !same_args {
        return path_err("the receipt is not this cell");
    }
    if st(rc, "asof") > asof {
        return fail(Code::RootInput, "the input's receipt is after the result's asof");
    }
    if issued.is_some_and(|i| st(rc, "issued") > i) {
        return fail(Code::Spec(ErrorCode::TimeOrder), "the input's receipt was issued after the result");
    }
    let hash = receipt_hash(jcs)?;
    Ok(input_leaf(&hex32(&hash)))
}

fn sum_path(v: &Value) -> RootResult<Vec<SumTriple>> {
    let Value::Array(list) = v else {
        return path_err("a sum part's path is a list");
    };
    list.iter()
        .map(|x| {
            let ok =
                has_members(x, &["h", "S", "A"], &[]) && x.get("h").and_then(Value::as_str).is_some_and(lexical_hex64);
            match (ok, x.get("S").and_then(Value::as_str), x.get("A").and_then(Value::as_str)) {
                (true, Some(s), Some(a)) => SumTriple::new(hex32(st(x, "h")), s, a)
                    .or_else(|_| path_err("a sibling's S or A is not a canonical number of at most 300 characters")),
                _ => path_err("a sibling is {h, S, A}"),
            }
        })
        .collect()
}

/// A sum part's top leaf: `SHA-256(0x05 ‖ entry hash ‖ u32le j ‖ h ‖ num(S) ‖ num(A))`.
pub(super) fn sum_top_leaf(eh: &[u8; 32], j: u32, t: &SumTriple) -> RootResult<[u8; 32]> {
    let mut b = vec![0x05];
    b.extend(eh);
    b.extend(j.to_le_bytes());
    b.extend(t.h());
    let (s, a) = t.parts();
    for d in [s, a] {
        b.extend(d.encode().map_err(|_| RootError::new(Code::RootSum, "", "an exponent past i16le"))?);
    }
    Ok(sha256(&b))
}

fn decimal_field(v: &Value, k: &str) -> RootResult<Dec> {
    match v.get(k).and_then(Value::as_str).map(Dec::parse) {
        Some(Ok(d)) => Ok(d),
        _ => path_err("part_sums are canonical numbers"),
    }
}

/// 9.1: the verification of one cell's receipt, steps 0 to 9, stopping at the first failure.
/// Ok: the object's id.
pub fn verify_receipt(held: &Held, receipt: &Value) -> RootResult<String> {
    let (oid, part_bits) = object_and_job(held)?;
    verify_one(held, None, &oid, part_bits, receipt)
}

/// The dictionaries checked so far, by root, types and entries, with the result of the check.
pub(super) type Known = std::sync::Mutex<std::collections::HashMap<(String, Vec<String>, u64), RootResult<()>>>;

/// What [`Held::prepare`] gives: a root's receipt-independent checks, done once. Its
/// [`verify_receipt`](PreparedHeld::verify_receipt) gives what [`verify_receipt`] gives for the
/// same root and receipt.
#[derive(Debug)]
pub struct PreparedHeld<'a> {
    held: Held<'a>,
    id: String,
    part_bits: u32,
    known: Known,
}

pub(super) fn prepare(held: Held<'_>) -> RootResult<PreparedHeld<'_>> {
    let (id, part_bits) = object_and_job(&held)?;
    let known = Known::default();
    Ok(PreparedHeld { held, id, part_bits, known })
}

impl PreparedHeld<'_> {
    /// 9.1 for one receipt: the same arguments and the same result as
    /// [`verify_receipt`] with the held root.
    pub fn verify_receipt(&self, receipt: &Value) -> RootResult<String> {
        verify_one(&self.held, Some(&self.known), &self.id, self.part_bits, receipt)
    }
}

fn verify_one(held: &Held, known: Option<&Known>, oid: &str, part_bits: u32, receipt: &Value) -> RootResult<String> {
    const CELL: [&str; 11] = [
        "args",
        "entry",
        "entry_index",
        "function",
        "index",
        "manifest_path",
        "part",
        "part_path",
        "top_path",
        "type",
        "value",
    ];
    let (o, j) = (held.object, held.job);
    let p = 1u64 << part_bits;
    if !has_members(receipt, &CELL, &["part_sums", "receipt"]) {
        return path_err("the receipt's members");
    }
    let r = receipt;
    let args = arg_list(r)?;
    let get = |k: &str| r.get(k).unwrap_or(&Value::Null);
    let names: Vec<&str> = functions(j).iter().map(|f| st(f, "name")).collect();
    let Some(at_names) = names.iter().position(|n| Some(*n) == get("function").as_str()) else {
        return manifest("the function is not in the job");
    };
    if get("entry_index").as_str() != Some(at_names.to_string().as_str()) {
        return manifest("entry_index is not the function's position in the job");
    }
    let e = get("entry");
    let (eh, widths) = entry_at(held, part_bits, e, get("entry_index"), get("manifest_path"))?;
    if st(e, "function") != st(r, "function") || e.get("type") != r.get("type") {
        return manifest("the entry is not the receipt's function and type");
    }
    for (_, t, v) in &args {
        if !TYPES.contains(t) {
            return fail(Code::RootPlace, "an argument of an unknown type");
        }
        check_value(t, v)?;
    }
    check_value(st(r, "type"), get("value"))?;
    let codes = key_codes(held, known, e, &args)?;
    let index = radix(&codes, &widths)?;
    if get("index").as_str() != Some(index.to_string().as_str()) {
        return fail(Code::RootPlace, "the index is not the one computed from the key");
    }
    let (jp, at) = (index / p, index % p);
    let size = num(e, "size");
    let psize = p.min(size.saturating_sub(jp * p));
    if get("part").as_str() != Some(jp.to_string().as_str()) {
        return fail(Code::RootPlace, "part is not floor(index / P)");
    }
    let leaf = if st(e, "role") == "input" {
        input_receipt(held, e, r, &args)?
    } else {
        if r.get("receipt").is_some() {
            return path_err("a computed cell carries no publisher's receipt");
        }
        let list = Value::Array(
            args.iter()
                .map(|(n, t, v)| {
                    Value::Object(vec![
                        ("name".into(), Value::String((*n).into())),
                        ("type".into(), Value::String((*t).into())),
                        ("value".into(), (*v).clone()),
                    ])
                })
                .collect(),
        );
        cell_leaf(st(r, "function"), &list, st(r, "type"), get("value"))?
    };
    let top = hex_path(get("top_path"), "top_path is a list of hashes")?;
    let jp32 = jp as u32;
    let tl = if st(e, "tree") == "sum" {
        let path = sum_path(get("part_path"))?;
        let ps = get("part_sums");
        if !has_members(ps, &["S", "A"], &[]) {
            return path_err("part_sums is {S, A}");
        }
        let (ps_s, ps_a) = (decimal_field(ps, "S")?, decimal_field(ps, "A")?);
        let v = decimal_of(st(r, "type"), get("value"))?;
        let start = SumTriple::from_dec(leaf, v, v.abs())?;
        let t = walk(at, psize, start, &path, sum_node)?;
        let (ts, ta) = t.parts();
        if *ts != ps_s || *ta != ps_a {
            return path_err("the part's S and A are not part_sums");
        }
        sum_top_leaf(&eh, jp32, &t)?
    } else {
        let path = hex_path(get("part_path"), "part_path is a list of hashes")?;
        if r.get("part_sums").is_some() {
            return path_err("part_sums on a plain part");
        }
        let top_h = walk(at, psize, leaf, &path, |l, r| Ok(plain_node(l, r)))?;
        plain_top_leaf(&eh, jp32, &top_h)
    };
    let reached = walk(num(e, "base").saturating_add(jp), num(o, "parts"), tl, &top, |l, r| Ok(plain_node(l, r)))?;
    if to_hex(&reached) != st(o, "root") {
        return path_err("the top path does not reach the root");
    }
    Ok(oid.to_string())
}

/// 9.7: the whole manifest, with the job. The entries number `entries`; the first are the job's
/// functions in order, the rest its outputs; their hashes give `manifest_root`; each `base` is
/// the sum of the parts before it; the parts and sizes total the object's `parts` and `cells`;
/// each output's reads are checked (M3). With every top leaf too, `root` and `inputs_root` are
/// checked (`E_ROOT_PATH`). Ok: the object's id.
pub fn check_manifest(held: &Held, entries: &Value, top_leaves: Option<&[[u8; 32]]>) -> RootResult<String> {
    let (o, j) = (held.object, held.job);
    let (oid, part_bits) = object_and_job(held)?;
    let fs = functions(j);
    let outs = match j.get("outputs") {
        Some(Value::Array(a)) => a.as_slice(),
        _ => &[],
    };
    let Value::Array(list) = entries else {
        return manifest("entries is a list");
    };
    if list.len() != fs.len() + outs.len() || list.len().to_string() != st(o, "entries") {
        return manifest("the entries are not the object's entries");
    }
    let (mut base, mut cells, mut input_parts) = (0u64, 0u64, 0u64);
    let overflow = || RootError::new(Code::RootManifest, "", "a total past 2^64");
    for (i, e) in list.iter().enumerate().take(fs.len()) {
        entry_widths(e, part_bits)?;
        let jf = &fs[i];
        if st(jf, "name") != st(e, "function")
            || st(jf, "fn_hash") != st(e, "fn_hash")
            || st(jf, "role") != st(e, "role")
        {
            return manifest("an entry is not the job's function");
        }
        check_sources(j, e)?;
        if num(e, "base") != base {
            return manifest("base is not the sum of the parts before");
        }
        base = base.checked_add(num(e, "parts")).ok_or_else(overflow)?;
        cells = cells.checked_add(num(e, "size")).ok_or_else(overflow)?;
        if st(e, "role") == "input" {
            input_parts += num(e, "parts");
        }
    }
    let fn_entries: Vec<&Value> = list[..fs.len()].iter().collect();
    for (k, e) in list[fs.len()..].iter().enumerate() {
        check_output(e)?;
        if st(e, "output") != outs[k].as_str().unwrap_or("") {
            return manifest("an output is not the job's");
        }
        check_reads(e, j, &fn_entries)?;
    }
    let hashes: Vec<[u8; 32]> = list.iter().map(entry_hash).collect();
    if to_hex(&mth(&hashes)?) != st(o, "manifest_root") {
        return manifest("the entries do not make manifest_root");
    }
    if base != num(o, "parts") || cells != num(o, "cells") {
        return manifest("the object's parts or cells are not the entries' totals");
    }
    if let Some(tops) = top_leaves {
        if tops.len() as u64 != base || to_hex(&mth(tops)?) != st(o, "root") {
            return path_err("the top leaves do not make root");
        }
        let inputs = if input_parts == 0 { sha256(b"") } else { mth(&tops[..input_parts as usize])? };
        if to_hex(&inputs) != st(o, "inputs_root") {
            return path_err("the input functions' top leaves do not make inputs_root");
        }
    }
    Ok(oid)
}
