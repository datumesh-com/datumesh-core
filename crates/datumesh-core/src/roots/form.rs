//! The exact forms of the manifest's objects and the job (5.7), ranges (5.1), dictionaries
//! (5.2, 5.6), places (5.3) and outputs' reads (5.5, 9.7).

use core::cmp::Ordering;

use super::num::{Dec, Mag, NumErr};
use super::tree::mth;
use super::value::{check_value, date_days, dictionary_entry, month_index, TYPES};
use super::{fail, Code, RootError, RootResult, LARGEST_DICTIONARY, LARGEST_DICTIONARY_BYTES, WHOLE_KEY_SET_MEMBER};
use crate::json::Value;
use crate::lexical;
use crate::lexical::to_hex;
use crate::ErrorCode;

pub(super) fn manifest<T>(detail: impl Into<String>) -> RootResult<T> {
    fail(Code::RootManifest, detail)
}

/// `v` is an object with every member of `req`, and no member outside `req` and `opt`.
pub(super) fn members(v: &Value, req: &[&str], opt: &[&str]) -> RootResult<()> {
    let Some(ms) = v.as_object() else {
        return manifest("not an object");
    };
    if ms.iter().any(|(k, _)| !req.contains(&k.as_str()) && !opt.contains(&k.as_str())) {
        return manifest("a member that is not in the form");
    }
    if req.iter().any(|k| v.get(k).is_none()) {
        return manifest("a member missing");
    }
    Ok(())
}

pub(super) fn text<'a>(v: Option<&'a Value>, what: &str) -> RootResult<&'a str> {
    match v.and_then(Value::as_str) {
        Some(s) => Ok(s),
        None => manifest(format!("{what} is not a string")),
    }
}

/// A count: `0` or `[1-9][0-9]*`, as a JSON string, within `[lo, hi]`; `code` when it is not.
pub(super) fn count(v: &Value, lo: u64, hi: Option<u64>, code: Code) -> RootResult<u64> {
    let Value::String(s) = v else {
        return fail(code, "a count is a JSON string");
    };
    let canonical =
        s == "0" || (s.starts_with(|c: char| ('1'..='9').contains(&c)) && s.bytes().all(|c| c.is_ascii_digit()));
    match s.parse::<u64>() {
        Ok(n) if canonical && n >= lo && hi.is_none_or(|h| n <= h) => Ok(n),
        _ => fail(code, format!("not a count in range: {s:?}")),
    }
}

pub(super) fn hex_of(v: &Value, digits: usize, code: Code) -> RootResult<()> {
    match v {
        Value::String(s) if lexical::check_hex(s, digits, "$").is_ok() => Ok(()),
        _ => fail(code, "not lower-case hex of the right length"),
    }
}

pub(super) fn hex64(v: &Value) -> RootResult<()> {
    hex_of(v, 64, Code::RootManifest)
}

fn arg_name(v: &Value) -> RootResult<()> {
    match v {
        Value::String(s) => lexical::check_arg_name(s, "$").map_err(Into::into),
        _ => manifest("an argument name is a string"),
    }
}

pub(super) fn fn_name(v: &Value) -> RootResult<()> {
    match v {
        Value::String(s) => lexical::check_function_name(s, "$").map_err(Into::into),
        _ => manifest("a function name is a string"),
    }
}

/// A list of `lo` to `hi` distinct argument names.
pub(super) fn names_list(v: &Value, lo: usize, hi: usize) -> RootResult<Vec<&str>> {
    let Value::Array(list) = v else {
        return manifest("not a list");
    };
    if list.len() < lo || list.len() > hi {
        return manifest("a list of the wrong length");
    }
    let mut out: Vec<&str> = Vec::new();
    for k in list {
        arg_name(k)?;
        let name = k.as_str().unwrap_or("");
        if out.contains(&name) {
            return manifest("a key named twice");
        }
        out.push(name);
    }
    Ok(out)
}

pub(super) fn is_label(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=64).contains(&b.len())
        && b[0].is_ascii_lowercase()
        && b.iter().all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_')
}

fn is_type(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|t| TYPES.contains(t))
}

const RANGED: [&str; 5] = ["number", "integer", "date", "year", "month"];

// ------------------------------------------------------------------ 5.1: ranges

/// A regular range's measure of `x` from `lo`, in the type's own unit, as an exact decimal.
fn measure(ty: &str, lo: &str, x: &str) -> RootResult<Dec> {
    let wide = || RootError::new(Code::RootManifest, "", "a measure wider than the sum type");
    match ty {
        "number" | "integer" => {
            let p = |s: &str| Dec::parse(s).map_err(|_: NumErr| wide());
            p(x)?.sub(&p(lo)?).ok_or_else(wide)
        }
        "date" => Ok(Dec::from_i64(date_days(x) - date_days(lo))),
        "year" => Ok(Dec::from_i64(x.parse::<i64>().unwrap_or(0) - lo.parse::<i64>().unwrap_or(0))),
        _ => Ok(Dec::from_i64(month_index(x) - month_index(lo))),
    }
}

/// What `num / step` is.
pub(super) enum Quotient {
    NotWhole,
    Negative,
    Whole(Mag),
}

pub(super) fn quotient(num: &Dec, step: &Dec) -> RootResult<Quotient> {
    if num.is_zero() {
        return Ok(Quotient::Whole(Mag::from_u64(0)));
    }
    let Some((n, s, _)) = Dec::align(&num.abs(), &step.abs()) else {
        return manifest("a range measured past the sum type");
    };
    let (q, r) = n.divrem(&s);
    Ok(if !r.is_zero() {
        Quotient::NotWhole
    } else if num.is_neg() != step.is_neg() {
        Quotient::Negative
    } else {
        Quotient::Whole(q)
    })
}

/// A regular group, read: its type, bounds, step, and width.
pub(super) struct Regular<'a> {
    pub ty: &'a str,
    pub lo: &'a str,
    pub step_dec: Dec,
    pub width: u64,
}

impl Regular<'_> {
    /// The code of `x` (already of the type): `Some(c)` when `(x - lo) / step` is a whole number
    /// in `[0, width)`, else `None`.
    pub fn code_of(&self, x: &str) -> RootResult<Option<u64>> {
        Ok(match quotient(&measure(self.ty, self.lo, x)?, &self.step_dec)? {
            Quotient::Whole(q) => q.to_u64().filter(|&c| c < self.width),
            _ => None,
        })
    }
}

pub(super) fn is_regular(g: &Value) -> bool {
    g.get("regular").is_some()
}

pub(super) fn regular_group(g: &Value) -> RootResult<Regular<'_>> {
    members(g, &["keys", "regular", "type"], &[])?;
    let keys = g.get("keys");
    match keys {
        Some(Value::Array(k)) if k.len() == 1 => arg_name(&k[0])?,
        _ => return manifest("a regular group is exactly one key position"),
    }
    let Some(ty) = g.get("type").and_then(Value::as_str).filter(|t| RANGED.contains(t)) else {
        return manifest("a range is of number, integer, date, year or month");
    };
    let r = g.get("regular").unwrap_or(&Value::Null);
    members(r, &["hi", "lo", "step"], &[])?;
    let (lo, hi) = (r.get("lo"), r.get("hi"));
    for x in [lo, hi] {
        match x {
            Some(v @ Value::String(_)) => check_value(ty, v)?,
            _ => return fail(Code::Spec(ErrorCode::CanonType), "lo and hi are JSON strings (E18)"),
        }
    }
    let Some(Value::String(step)) = r.get("step") else {
        return fail(Code::Spec(ErrorCode::CanonType), "a step is a JSON string (E18)");
    };
    lexical::check_number(step, "$")?;
    let step_dec =
        Dec::parse(step).map_err(|_| RootError::new(Code::RootManifest, "", "a step wider than the type"))?;
    if step_dec.is_zero() || step_dec.is_neg() {
        return manifest("a step is greater than 0");
    }
    if ty != "number" && step_dec.exp() < 0 {
        return manifest("a step is whole for integer, date, year and month");
    }
    let (lo, hi) = (text(lo, "lo")?, text(hi, "hi")?);
    let width = match quotient(&measure(ty, lo, hi)?, &step_dec)? {
        Quotient::Whole(q) => q.to_u64().and_then(|q| q.checked_add(1)),
        _ => return manifest("hi is not lo plus a whole number of steps"),
    };
    let Some(width) = width else {
        return manifest("a range of more than 2^64 points");
    };
    Ok(Regular { ty, lo, step_dec, width })
}

// ------------------------------------------------------------------ 5.2: dictionaries

/// A dictionary group's descriptor, read.
pub(super) struct Dictionary<'a> {
    pub entries: u64,
    pub root: &'a str,
    pub types: Vec<&'a str>,
}

pub(super) fn dictionary_group(g: &Value) -> RootResult<Dictionary<'_>> {
    members(g, &["dictionary", "keys"], &[])?;
    let keys = names_list(g.get("keys").unwrap_or(&Value::Null), 1, 32)?;
    let d = g.get("dictionary").unwrap_or(&Value::Null);
    members(d, &["entries", "from", "root", "types"], &[])?;
    let entries = count(d.get("entries").unwrap_or(&Value::Null), 1, None, Code::RootManifest)?;
    if entries > u64::from(LARGEST_DICTIONARY) {
        return fail(Code::RootDict, "a dictionary of more than 65,536 entries is refused");
    }
    hex64(d.get("root").unwrap_or(&Value::Null))?;
    let types = match d.get("types") {
        Some(Value::Array(t)) if t.len() == keys.len() => t
            .iter()
            .map(|x| is_type(Some(x)).map_or_else(|| manifest("not a type"), Ok))
            .collect::<RootResult<Vec<_>>>()?,
        _ => return manifest("types are one per key"),
    };
    let f = d.get("from").unwrap_or(&Value::Null);
    members(f, &["function", "keys"], &[])?;
    fn_name(f.get("function").unwrap_or(&Value::Null))?;
    if names_list(f.get("keys").unwrap_or(&Value::Null), 1, 32)?.len() != keys.len() {
        return manifest("from.keys are one per key");
    }
    let root = text(d.get("root"), "root")?;
    Ok(Dictionary { entries, root, types })
}

/// 5.1, 5.2, 5.7: a group's form, and its width: a regular range's number of points, or a
/// dictionary's entries.
pub fn check_group(group: &Value) -> RootResult<u64> {
    if group.as_object().is_none() {
        return manifest("a group is an object");
    }
    if is_regular(group) {
        regular_group(group).map(|r| r.width)
    } else {
        dictionary_group(group).map(|d| d.entries)
    }
}

fn items(v: &Value) -> &[Value] {
    match v {
        Value::Array(a) => a,
        _ => &[],
    }
}

pub(super) fn key_cmp(ty: &str, a: &Value, b: &Value) -> Ordering {
    let (sa, sb) = (a.as_str().unwrap_or(""), b.as_str().unwrap_or(""));
    match ty {
        "number" | "integer" => match (Dec::parse(sa), Dec::parse(sb)) {
            (Ok(x), Ok(y)) => x.cmp_signed(&y),
            _ => Ordering::Equal,
        },
        "year" => sa.parse::<u32>().unwrap_or(0).cmp(&sb.parse::<u32>().unwrap_or(0)),
        "month" => month_index(sa).cmp(&month_index(sb)),
        "boolean" => matches!(a, Value::Bool(true)).cmp(&matches!(b, Value::Bool(true))),
        _ => sa.as_bytes().cmp(sb.as_bytes()),
    }
}

/// 5.2: a dictionary's fetched list, checked in the order of the draft: the count and size, the
/// form and lexical check of every value, the strict order, and the root.
pub(super) fn dictionary_entries<'a>(group: &Value, entries: &'a Value) -> RootResult<&'a [Value]> {
    #[cfg(feature = "test-switches")]
    super::DICTIONARY_CHECKS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    if is_regular(group) {
        return manifest("a regular group has no dictionary");
    }
    let d = dictionary_group(group)?;
    dictionary_list(&d, entries)
}

/// 5.2: the checks of a dictionary's fetched list against its descriptor.
pub(super) fn dictionary_list<'a>(d: &Dictionary<'_>, entries: &'a Value) -> RootResult<&'a [Value]> {
    let list = dictionary_shape(d.entries, &d.types, entries)?;
    if to_hex(&dictionary_root(&d.types, list)?) != d.root {
        return fail(Code::RootDict, "the entries do not make the root");
    }
    Ok(list)
}

/// 5.2 checks 2 to 4: the count and size, the form and lexical check of every value, and the
/// strict order. `stated` is the descriptor's `entries`.
pub(super) fn dictionary_shape<'a>(stated: u64, types: &[&str], entries: &'a Value) -> RootResult<&'a [Value]> {
    let Value::Array(list) = entries else {
        return fail(Code::RootDict, "a dictionary is a list");
    };
    if list.len() as u64 > u64::from(LARGEST_DICTIONARY) || list.len() as u64 != stated {
        return fail(Code::RootDict, "the dictionary does not have the entries its descriptor states");
    }
    if entries.to_jcs().len() > LARGEST_DICTIONARY_BYTES {
        return fail(Code::RootDict, "the dictionary is more than 1 MiB of JCS");
    }
    for e in list {
        match e {
            Value::Array(vs) if vs.len() == types.len() => {
                for (t, v) in types.iter().zip(vs) {
                    check_value(t, v)?;
                }
            }
            _ => return fail(Code::RootDict, "an entry is a list of one value per type"),
        }
    }
    for w in list.windows(2) {
        let (a, b) = (items(&w[0]), items(&w[1]));
        let ord = types.iter().zip(a.iter().zip(b)).map(|(t, (x, y))| key_cmp(t, x, y)).find(|o| *o != Ordering::Equal);
        if ord != Some(Ordering::Less) {
            return fail(Code::RootDict, "the entries are not strictly ascending");
        }
    }
    Ok(list)
}

/// 5.2: the root of checked entries, `MTH` over the entry leaves.
pub(super) fn dictionary_root(types: &[&str], list: &[Value]) -> RootResult<[u8; 32]> {
    let mut leaves = Vec::with_capacity(list.len());
    for (code, e) in list.iter().enumerate() {
        let key: Vec<(&str, &Value)> = types.iter().copied().zip(items(e).iter()).collect();
        leaves.push(dictionary_entry(code as u32, &key)?);
    }
    mth(&leaves)
}

/// 5.2: the group's form, then the five checks of a fetched dictionary in order.
pub fn check_dictionary(group: &Value, entries: &Value) -> RootResult<()> {
    check_group(group)?;
    dictionary_entries(group, entries).map(|_| ())
}

// ------------------------------------------------------------------ 5.4, 5.7: entries

/// The `(name, type)` of every key position of an entry, in group order.
pub(super) fn declared_keys(entry: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for g in groups_of(entry) {
        let ty = g.get("type").and_then(Value::as_str).unwrap_or("");
        let types: Vec<&str> = g
            .get("dictionary")
            .and_then(|d| d.get("types"))
            .and_then(|t| if let Value::Array(a) = t { Some(a) } else { None })
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        if let Some(Value::Array(keys)) = g.get("keys") {
            for (i, k) in keys.iter().filter_map(Value::as_str).enumerate() {
                out.push((k.to_string(), types.get(i).copied().unwrap_or(ty).to_string()));
            }
        }
    }
    out
}

pub(super) fn groups_of(entry: &Value) -> &[Value] {
    match entry.get("groups") {
        Some(Value::Array(g)) => g,
        _ => &[],
    }
}

/// A function entry's form, its groups, size and parts (5.4, 5.7). Returns the groups' widths.
pub(super) fn entry_widths(e: &Value, part_bits: u32) -> RootResult<Vec<u64>> {
    if part_bits > 32 {
        return manifest("part_bits is at most 32");
    }
    let p = 1u64 << part_bits;
    members(
        e,
        &["base", "fn_hash", "function", "groups", "parts", "role", "size", "tree", "type"],
        &["abs_sum", "size_column", "size_keys", "sum", WHOLE_KEY_SET_MEMBER],
    )?;
    let get = |k: &str| e.get(k).unwrap_or(&Value::Null);
    count(get("base"), 0, None, Code::RootManifest)?;
    hex64(get("fn_hash"))?;
    fn_name(get("function"))?;
    let tree = get("tree").as_str();
    if let Some(claim) = e.get(WHOLE_KEY_SET_MEMBER) {
        if !matches!(claim, Value::Bool(true)) {
            return manifest("the key set claim is exactly the JSON true");
        }
        if get("role").as_str() != Some("input") {
            return manifest("the key set claim is on an input function's entry only");
        }
    }
    if !matches!(get("role").as_str(), Some("input" | "computed")) || is_type(Some(get("type"))).is_none() {
        return manifest("role or type");
    }
    match tree {
        Some("sum") => {
            if !matches!(get("type").as_str(), Some("number" | "integer")) {
                return manifest("a sum tree is of number or integer");
            }
            let mut sums = Vec::new();
            for k in ["sum", "abs_sum"] {
                let Some(Value::String(t)) = e.get(k) else {
                    return manifest(format!("{k} is a canonical number"));
                };
                sums.push(Dec::parse(t).map_err(|_| {
                    RootError::new(Code::RootManifest, "", format!("{k} is not a canonical number within the type"))
                })?);
            }
            if sums[1].cmp_signed(&sums[0].abs()) == Ordering::Less {
                return manifest("abs_sum is below |sum|");
            }
            if e.get("size_column").is_some() != e.get("size_keys").is_some() {
                return manifest("size_column and size_keys go together");
            }
            if e.get("size_column").is_some() {
                fn_name(get("size_column"))?;
                names_list(get("size_keys"), 1, 32)?;
            }
        }
        Some("plain") => {
            if ["sum", "abs_sum", "size_column", "size_keys"].iter().any(|k| e.get(k).is_some()) {
                return manifest("sum members on a plain tree");
            }
        }
        _ => return manifest("tree is plain or sum"),
    }
    let Some(Value::Array(groups)) = e.get("groups") else {
        return manifest("groups is a list");
    };
    let widths = groups.iter().map(check_group).collect::<RootResult<Vec<u64>>>()?;
    let mut keys: Vec<&str> = Vec::new();
    for g in groups {
        for k in
            g.get("keys").and_then(|k| if let Value::Array(a) = k { Some(a.as_slice()) } else { None }).unwrap_or(&[])
        {
            keys.push(k.as_str().unwrap_or(""));
        }
    }
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.len() != keys.len() || keys.len() > 32 {
        return manifest("keys are distinct and at most 32");
    }
    if let Some(Value::Array(k)) = e.get("size_keys") {
        let kset: Vec<&str> = k.iter().filter_map(Value::as_str).collect();
        let mut cover: Vec<&str> = Vec::new();
        for g in groups {
            let gk: Vec<&str> = g
                .get("keys")
                .and_then(|k| if let Value::Array(a) = k { Some(a) } else { None })
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            if gk.iter().any(|x| kset.contains(x)) {
                cover.extend(gk);
            }
        }
        cover.sort_unstable();
        let mut want = kset.clone();
        want.sort_unstable();
        if !kset.iter().all(|x| keys.contains(x)) || cover != want {
            return manifest("size_keys are not whole groups of the function");
        }
    }
    let size = widths.iter().try_fold(1u128, |a, &w| a.checked_mul(u128::from(w)));
    let stated = count(get("size"), 1, None, Code::RootManifest)?;
    if size != Some(u128::from(stated)) {
        return manifest("size is not the product of the widths");
    }
    let parts = count(get("parts"), 1, Some(u64::from(u32::MAX)), Code::RootManifest)?;
    if parts != stated.div_ceil(p) {
        return manifest("parts is not size over P, rounded up");
    }
    Ok(widths)
}

/// 5.4, 5.7: a function entry's members and forms, its groups in order, its size and its parts,
/// with `P = 2^part_bits`.
pub fn check_entry(entry: &Value, part_bits: u32) -> RootResult<()> {
    entry_widths(entry, part_bits).map(|_| ())
}

// ------------------------------------------------------------------ 5.5, 5.7, 8.3: outputs and the job

/// 5.5, 5.7 (with E1): an output entry's form. A read's `select` is an object that may be empty.
pub fn check_output(output: &Value) -> RootResult<()> {
    members(output, &["output", "reads", "role"], &[])?;
    let label = output.get("output").and_then(Value::as_str);
    if output.get("role").and_then(Value::as_str) != Some("output") || !label.is_some_and(is_label) {
        return manifest("an output has a role output and a label");
    }
    let Some(Value::Array(reads)) = output.get("reads") else {
        return manifest("reads is a list");
    };
    if reads.is_empty() {
        return manifest("reads is not empty");
    }
    for rd in reads {
        members(rd, &["function", "select"], &[])?;
        fn_name(rd.get("function").unwrap_or(&Value::Null))?;
        let Some(Value::Object(sel)) = rd.get("select") else {
            return manifest("select is an object");
        };
        for (k, s) in sel {
            arg_name(&Value::String(k.clone()))?;
            let Some(ms) = s.as_object() else {
                return manifest("a selector is an object");
            };
            let mut names: Vec<&str> = ms.iter().map(|(n, _)| n.as_str()).collect();
            names.sort_unstable();
            if names != ["value"] && names != ["hi", "lo"] {
                return manifest("a selector is {value} or {lo, hi}");
            }
            if ms.iter().any(|(_, v)| !matches!(v, Value::String(_) | Value::Bool(_))) {
                return fail(Code::Spec(ErrorCode::CanonType), "a read's value is of the wrong JSON kind (E18)");
            }
        }
    }
    Ok(())
}

/// 5.7, 8.3: the job's members and forms.
pub fn check_job(job: &Value) -> RootResult<()> {
    members(job, &["arithmetic", "asof", "functions", "inputs_root", "outputs"], &[])?;
    let get = |k: &str| job.get(k).unwrap_or(&Value::Null);
    if get("arithmetic").as_str() != Some("decimal34") {
        return manifest("arithmetic is decimal34");
    }
    if !get("asof").as_str().is_some_and(|a| lexical::check_instant(a, "$").is_ok()) {
        return manifest("asof is an instant");
    }
    hex64(get("inputs_root"))?;
    let Value::Array(fs) = get("functions") else {
        return manifest("functions is a list");
    };
    if fs.is_empty() {
        return manifest("functions is not empty");
    }
    let mut names: Vec<&str> = Vec::new();
    let mut seen_computed = false;
    for f in fs {
        members(f, &["fn_hash", "name", "role"], &[])?;
        hex64(f.get("fn_hash").unwrap_or(&Value::Null))?;
        fn_name(f.get("name").unwrap_or(&Value::Null))?;
        let name = f.get("name").and_then(Value::as_str).unwrap_or("");
        if names.contains(&name) {
            return manifest("a function named twice");
        }
        names.push(name);
        match f.get("role").and_then(Value::as_str) {
            Some("computed") => seen_computed = true,
            Some("input") if seen_computed => return manifest("an input after a computed function"),
            Some("input") => {}
            _ => return manifest("role is input or computed"),
        }
    }
    let Value::Array(outs) = get("outputs") else {
        return manifest("outputs is a list");
    };
    let mut labels: Vec<&str> = Vec::new();
    for o in outs {
        match o.as_str() {
            Some(l) if is_label(l) && !labels.contains(&l) => labels.push(l),
            _ => return manifest("outputs are distinct labels"),
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ 5.3: the index

/// `(((c_1) × w_2 + c_2) × w_3 + ...) × w_r + c_r`.
pub(super) fn radix(codes: &[u64], widths: &[u64]) -> RootResult<u64> {
    let mut i = 0u64;
    for (c, w) in codes.iter().zip(widths) {
        i = match i.checked_mul(*w).and_then(|x| x.checked_add(*c)) {
            Some(x) => x,
            None => return manifest("an index past 2^64"),
        };
    }
    Ok(i)
}

/// The codes of `index`, split over `widths` (the inverse of [`radix`]).
pub(super) fn unradix(mut index: u64, widths: &[u64]) -> Vec<u64> {
    let mut out = vec![0; widths.len()];
    for k in (0..widths.len()).rev() {
        let w = widths[k].max(1);
        out[k] = index % w;
        index /= w;
    }
    out
}

// ------------------------------------------------------------------ 9.7: an output's reads

/// E18: a read's value of the wrong JSON kind for its key's type is `E_CANON_TYPE`, the kind
/// coming before the spelling.
fn wrong_kind(ty: &str, v: &Value) -> RootResult<()> {
    let ok = if ty == "boolean" { matches!(v, Value::Bool(_)) } else { matches!(v, Value::String(_)) };
    if ok {
        Ok(())
    } else {
        fail(Code::Spec(ErrorCode::CanonType), "a read's value is of the wrong JSON kind (E18)")
    }
}

/// 9.7 (M3): each read of `output` names a function of the job and selects only its keys: a
/// `value` by its key's lexical check, `lo` and `hi` only on a regular range's key, both on the
/// range's grid, with `lo <= hi`. `entries` are the function entries.
pub(super) fn check_reads(output: &Value, job: &Value, entries: &[&Value]) -> RootResult<()> {
    let Some(Value::Array(reads)) = output.get("reads") else {
        return manifest("reads is a list");
    };
    let Some(Value::Array(fs)) = job.get("functions") else {
        return manifest("the job has functions");
    };
    for rd in reads {
        let name = rd.get("function").and_then(Value::as_str).unwrap_or("");
        if !fs.iter().any(|f| f.get("name").and_then(Value::as_str) == Some(name)) {
            return manifest("a read of a function that is not the job's");
        }
        let Some(entry) = entries.iter().find(|e| e.get("function").and_then(Value::as_str) == Some(name)) else {
            return manifest("a read of a function with no entry");
        };
        let Some(sel) = rd.get("select").and_then(Value::as_object) else {
            return manifest("select is an object");
        };
        for (k, s) in sel {
            let found = groups_of(entry).iter().find_map(|g| {
                let keys = match g.get("keys") {
                    Some(Value::Array(a)) => a.as_slice(),
                    _ => &[],
                };
                let i = keys.iter().position(|x| x.as_str() == Some(k))?;
                Some((g, i))
            });
            let Some((g, i)) = found else {
                return manifest("a read selects a key the function does not have");
            };
            let ty = if is_regular(g) {
                g.get("type").and_then(Value::as_str).unwrap_or("")
            } else {
                match g.get("dictionary").and_then(|d| d.get("types")) {
                    Some(Value::Array(t)) => t.get(i).and_then(Value::as_str).unwrap_or(""),
                    _ => "",
                }
            };
            if let Some(v) = s.get("value") {
                wrong_kind(ty, v)?;
                if check_value(ty, v).is_err() {
                    return manifest("a read's value fails its key's lexical check");
                }
                continue;
            }
            if !is_regular(g) {
                return manifest("lo and hi select only on a regular range");
            }
            let reg = regular_group(g)?;
            let (Some(lo), Some(hi)) = (s.get("lo"), s.get("hi")) else {
                return manifest("lo and hi");
            };
            for x in [lo, hi] {
                wrong_kind(ty, x)?;
                if check_value(ty, x).is_err() {
                    return manifest("a read's lo or hi fails its key's lexical check");
                }
                if reg.code_of(x.as_str().unwrap_or(""))?.is_none() {
                    return manifest("a read's lo or hi is not on the range's grid");
                }
            }
            let (lo, hi) = (lo.as_str().unwrap_or(""), hi.as_str().unwrap_or(""));
            if measure(ty, lo, hi)?.is_neg() {
                return manifest("a read's lo is after its hi");
            }
        }
    }
    Ok(())
}
