//! The auditor's checks and draws: the sums (9.3 step 0), the size column (9.4 step 0), inputs
//! and dictionary sources (9.6), and the draws by cell, value and size (9.2 to 9.4), with 9.5's bound.

use core::cmp::Ordering;
use std::collections::BTreeSet;

use super::form::{
    check_group, dictionary_entries, dictionary_group, groups_of, is_regular, manifest, radix, regular_group, unradix,
};
use super::num::{Dec, Mag};
use super::tree::{plain_node, walk, SumTriple};
use super::value::cell_number;
use super::verify::{entry_at, hex32, object_and_job, sum_top_leaf};
use super::{fail, Code, Held, RootError, RootResult, WHOLE_KEY_SET_MEMBER};
use crate::json::Value;
use crate::lexical::to_hex;
use crate::sha256;

fn st<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn num(v: &Value, k: &str) -> u64 {
    st(v, k).parse().unwrap_or(0)
}

fn wide() -> RootError {
    RootError::new(Code::RootSum, "", "a sum wider than the type")
}

/// 9.3 step 0 for one function: the entry with its path, then every part's `(h, S, A)` with its
/// top path. Returns the groups' widths.
fn sums_of(held: &Held, part_bits: u32, function: &Value) -> RootResult<Vec<u64>> {
    let (Some(entry), Some(index), Some(path)) =
        (function.get("entry"), function.get("entry_index"), function.get("manifest_path"))
    else {
        return manifest("a function is {entry, entry_index, manifest_path, parts}");
    };
    let (eh, widths) = entry_at(held, part_bits, entry, index, path)?;
    if st(entry, "tree") != "sum" {
        return manifest("not a sum tree");
    }
    let Some(Value::Array(parts)) = function.get("parts") else {
        return manifest("parts is a list");
    };
    if parts.len() as u64 != num(entry, "parts") {
        return manifest("the parts are not the entry's parts");
    }
    let o = held.object;
    let (mut s, mut a) = (Dec::ZERO, Dec::ZERO);
    for (j, p) in parts.iter().enumerate() {
        let ok = p.as_object().is_some_and(|m| m.len() == 4)
            && ["h", "S", "A", "top_path"].iter().all(|k| p.get(k).is_some());
        if !ok || !crate::lexical::check_hex(st(p, "h"), 64, "$").is_ok() {
            return fail(Code::RootPath, "a part is {h, S, A, top_path}");
        }
        let triple = match SumTriple::new(hex32(st(p, "h")), st(p, "S"), st(p, "A")) {
            Err(_) => {
                return fail(Code::RootPath, "a part's S or A is not a canonical number of at most 300 characters")
            }
            Ok(t) => t,
        };
        let top = match p.get("top_path") {
            Some(Value::Array(t)) => t
                .iter()
                .map(|x| match x.as_str() {
                    Some(h) if crate::lexical::check_hex(h, 64, "$").is_ok() => Ok(hex32(h)),
                    _ => fail(Code::RootPath, "top_path is a list of hashes"),
                })
                .collect::<RootResult<Vec<_>>>()?,
            _ => return fail(Code::RootPath, "top_path is a list of hashes"),
        };
        let (ps, pa) = triple.parts();
        if pa.cmp_signed(&ps.abs()) == Ordering::Less {
            return fail(Code::RootSum, "a part's A is below |S|");
        }
        let tl = sum_top_leaf(&eh, j as u32, &triple)?;
        let reached = walk(num(entry, "base") + j as u64, num(o, "parts"), tl, &top, |l, r| Ok(plain_node(l, r)))?;
        if to_hex(&reached) != st(o, "root") {
            return fail(Code::RootPath, "a part's top path does not reach the root");
        }
        s = s.add(ps).ok_or_else(wide)?;
        a = a.add(pa).ok_or_else(wide)?;
    }
    let stated = |k: &str| Dec::parse(st(entry, k)).map_err(|_| wide());
    if s != stated("sum")? || a != stated("abs_sum")? {
        return fail(Code::RootSum, "the parts do not total the entry's sum and abs_sum");
    }
    Ok(widths)
}

/// 9.3 step 0: the function's entry with its manifest path, and every part's `(h, S, A)` with its
/// top path, checked to `root` (`E_ROOT_PATH`), `A >= |S|` for each part and the totals against
/// the entry's `sum` and `abs_sum` (`E_ROOT_SUM`). `function` is `{entry, entry_index,
/// manifest_path, parts: [{h, S, A, top_path}]}`.
pub fn check_sums(held: &Held, function: &Value) -> RootResult<()> {
    let (_, part_bits) = object_and_job(held)?;
    sums_of(held, part_bits, function).map(|_| ())
}

fn touching(entry: &Value, keys: &[&str]) -> Vec<Vec<u8>> {
    let mut gs: Vec<Vec<u8>> = groups_of(entry)
        .iter()
        .filter(|g| matches!(g.get("keys"), Some(Value::Array(k)) if k.iter().any(|x| x.as_str().is_some_and(|x| keys.contains(&x)))))
        .map(Value::to_jcs)
        .collect();
    gs.sort();
    gs
}

fn size_keys(entry: &Value) -> Vec<&str> {
    match entry.get("size_keys") {
        Some(Value::Array(k)) => k.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    }
}

/// 9.4 step 0: the size column's entry is the function's `size_column`, an input with a sum tree;
/// `size_keys` are whole groups of both, and those groups are equal in both entries
/// (`E_ROOT_MANIFEST`); then 9.3 step 0 for both (`E_ROOT_SUM`).
pub fn check_size_column(held: &Held, function: &Value, size_column: &Value) -> RootResult<()> {
    let (_, part_bits) = object_and_job(held)?;
    let entry_of = |f: &Value| -> RootResult<Value> {
        match (f.get("entry"), f.get("entry_index"), f.get("manifest_path")) {
            (Some(e), Some(i), Some(p)) => {
                entry_at(held, part_bits, e, i, p)?;
                Ok(e.clone())
            }
            _ => manifest("a function is {entry, entry_index, manifest_path, parts}"),
        }
    };
    let (fe, se) = (entry_of(function)?, entry_of(size_column)?);
    if fe.get("size_column").is_none() || st(&se, "function") != st(&fe, "size_column") {
        return manifest("not the function's size column");
    }
    if st(&se, "role") != "input" || st(&se, "tree") != "sum" {
        return manifest("the size column is an input with a sum tree");
    }
    let k = size_keys(&fe);
    let covered: BTreeSet<&str> = groups_of(&se)
        .iter()
        .filter_map(|g| match g.get("keys") {
            Some(Value::Array(ks)) => Some(ks.iter().filter_map(Value::as_str).collect::<Vec<_>>()),
            _ => None,
        })
        .filter(|ks| ks.iter().any(|x| k.contains(x)))
        .flatten()
        .collect();
    if touching(&fe, &k) != touching(&se, &k) || covered != k.iter().copied().collect::<BTreeSet<_>>() {
        return manifest("size_keys are not the same whole groups in both entries");
    }
    sums_of(held, part_bits, function)?;
    sums_of(held, part_bits, size_column)?;
    Ok(())
}

/// 9.6 (N6): every stored function the calculation reads, `[{name, fn_hash}]`, is an input of
/// the job with that `fn_hash`, else `E_ROOT_INPUT`.
pub fn check_inputs(held: &Held, stored_reads: &Value) -> RootResult<()> {
    object_and_job(held)?;
    let Value::Array(reads) = stored_reads else {
        return manifest("stored reads are a list");
    };
    let fs = match held.job.get("functions") {
        Some(Value::Array(f)) => f.as_slice(),
        _ => &[],
    };
    for rd in reads {
        let ok = fs.iter().any(|f| {
            st(f, "name") == st(rd, "name") && st(f, "role") == "input" && st(f, "fn_hash") == st(rd, "fn_hash")
        });
        if !ok {
            return fail(Code::RootInput, format!("{} is not a declared input", st(rd, "name")));
        }
    }
    Ok(())
}

/// What an audit may turn on. Every option is off by default.
#[derive(Clone, Copy, Debug, Default)]
pub struct AuditOptions {
    full_key_set: bool,
}

impl AuditOptions {
    /// The full key set option of 9.6 (4.3): test every input against the publisher's whole
    /// stored key set.
    pub fn with_full_key_set(self, on: bool) -> AuditOptions {
        AuditOptions { full_key_set: on }
    }
}

/// How far an input's `all_rows_traced` claim was taken (9.6, 4.3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeySetClaim {
    /// The option was off, and the publisher is not the first party: the claim is accepted as the first party's word.
    NotTested,
    /// The option was on and the claim holds.
    Tested,
    /// The publisher is the first party, with the option on or off: the claim is not tested and proves nothing.
    FirstParty,
}

impl KeySetClaim {
    /// As a vector's `claim` writes it: `not tested`, `tested`, `first party`.
    pub const fn as_str(self) -> &'static str {
        match self {
            KeySetClaim::NotTested => "not tested",
            KeySetClaim::Tested => "tested",
            KeySetClaim::FirstParty => "first party",
        }
    }
}

fn dict(msg: &str) -> RootError {
    RootError::new(Code::RootDict, "", msg)
}

/// 9.6 (4.3.2): one input function's `entry` against the publisher's whole stored key set as of
/// `asof` (`publisher_keys`: a list of `{key: {type, value}}`). With the option off nothing is
/// tested, and a claim is `NotTested`. With it on, an entry with the claim must commit exactly
/// the stored keys, and one without it exactly the stored keys within its regular groups'
/// ranges, else `E_ROOT_DICT`: a dictionary group does not narrow the set, so a dictionary that
/// leaves out a stored value, or a committed key the publisher does not store, is refused.
/// `Ok(None)`: no claim. A claim of a publisher that is the first party is `FirstParty` and is
/// never tested; `false` is refused as `E_ROOT_MANIFEST`.
pub fn check_key_set(
    entry: &Value,
    dictionaries: &Value,
    publisher_keys: &Value,
    publisher: &str,
    first_party: &str,
    options: &AuditOptions,
) -> RootResult<Option<KeySetClaim>> {
    let claim = match entry.get(WHOLE_KEY_SET_MEMBER) {
        None => false,
        Some(Value::Bool(true)) => true,
        Some(_) => return manifest("the key set claim is exactly the JSON true"),
    };
    if claim && st(entry, "role") != "input" {
        return manifest("the key set claim is on an input function's entry only");
    }
    if claim && publisher == first_party {
        // The first party can make its own key set anything it likes: the claim is never tested.
        return Ok(Some(KeySetClaim::FirstParty));
    }
    if !options.full_key_set {
        return Ok(claim.then_some(KeySetClaim::NotTested));
    }
    let groups = groups_of(entry);
    // For each group: its key names and either a regular range or the dictionary's tuples.
    enum Place<'a> {
        Range(Box<super::form::Regular<'a>>),
        Dict(BTreeSet<Vec<Vec<u8>>>),
    }
    let mut places = Vec::new();
    let mut names: Vec<(&str, usize)> = Vec::new(); // key name, group index
    let mut width: u128 = 1;
    for (gi, g) in groups.iter().enumerate() {
        let w = check_group(g)?;
        width = width.saturating_mul(u128::from(w));
        let keys: Vec<&str> = match g.get("keys") {
            Some(Value::Array(k)) => k.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        names.extend(keys.iter().map(|k| (*k, gi)));
        if is_regular(g) {
            places.push(Place::Range(Box::new(regular_group(g)?)));
        } else {
            let root = g.get("dictionary").and_then(|d| d.get("root")).and_then(Value::as_str).unwrap_or("");
            let Some(list) = dictionaries.get(root) else {
                return Err(dict("the dictionary is not held"));
            };
            let list = dictionary_entries(g, list)?;
            let set = list
                .iter()
                .map(|e| match e {
                    Value::Array(vs) => vs.iter().map(Value::to_jcs).collect(),
                    _ => Vec::new(),
                })
                .collect();
            places.push(Place::Dict(set));
        }
    }
    let types: Vec<(String, String)> = super::form::declared_keys(entry);
    let Value::Array(cells) = publisher_keys else {
        return Err(dict("the publisher's keys are a list"));
    };
    // The distinct stored keys that the entry's rule selects, each as its tuple of values.
    let mut selected: BTreeSet<Vec<Vec<u8>>> = BTreeSet::new();
    for cell in cells {
        let mut vals: Vec<&Value> = Vec::new();
        for (k, t) in &types {
            match cell.get(k) {
                Some(c) if c.get("type").and_then(Value::as_str) == Some(t.as_str()) => match c.get("value") {
                    Some(v) => vals.push(v),
                    None => return Err(dict("a stored key has no value")),
                },
                _ => return Err(dict("a stored key is not of the entry's key type")),
            }
        }
        let (mut inside, mut lands) = (true, true);
        let mut tuples: Vec<Vec<Vec<u8>>> = places.iter().map(|_| Vec::new()).collect();
        for (i, (_, gi)) in names.iter().enumerate() {
            match &places[*gi] {
                Place::Range(r) => {
                    let on = match vals[i] {
                        Value::String(x) => r.code_of(x)?.is_some(),
                        _ => false,
                    };
                    inside &= on;
                }
                Place::Dict(_) => tuples[*gi].push(vals[i].to_jcs()),
            }
        }
        for (gi, pl) in places.iter().enumerate() {
            if let Place::Dict(set) = pl {
                lands &= set.contains(&tuples[gi]);
            }
        }
        if claim || inside {
            if !(inside && lands) {
                return Err(dict("a stored key is not committed"));
            }
            selected.insert(vals.iter().map(|v| v.to_jcs()).collect());
        }
    }
    if width != selected.len() as u128 {
        return Err(dict("the input does not commit exactly the stored keys"));
    }
    Ok(claim.then_some(if publisher == first_party { KeySetClaim::FirstParty } else { KeySetClaim::Tested }))
}

/// 9.6 (N10): the dictionary is checked (5.2), and its entries are exactly the distinct tuples of
/// `from.keys` over the cells of `from.function` (`input_cells`: a list of `{key: {type, value}}`),
/// else `E_ROOT_DICT`.
pub fn check_dictionary_source(group: &Value, dictionary: &Value, input_cells: &Value) -> RootResult<()> {
    check_group(group)?;
    let entries = dictionary_entries(group, dictionary)?;
    let d = dictionary_group(group)?;
    let from = match group.get("dictionary").and_then(|d| d.get("from")).and_then(|f| f.get("keys")) {
        Some(Value::Array(k)) => k.iter().filter_map(Value::as_str).collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    let Value::Array(cells) = input_cells else {
        return fail(Code::RootDict, "the input cells are a list");
    };
    let mut got: BTreeSet<Vec<Vec<u8>>> = BTreeSet::new();
    for cell in cells {
        let mut tuple = Vec::new();
        for (k, t) in from.iter().zip(&d.types) {
            match cell.get(k) {
                Some(c) if c.get("type").and_then(Value::as_str) == Some(t) && c.get("value").is_some() => {
                    tuple.push(c.get("value").map(Value::to_jcs).unwrap_or_default());
                }
                _ => return fail(Code::RootDict, "the source's key is not of the dictionary's type"),
            }
        }
        got.insert(tuple);
    }
    let want: BTreeSet<Vec<Vec<u8>>> = entries
        .iter()
        .map(|e| match e {
            Value::Array(vs) => vs.iter().map(Value::to_jcs).collect(),
            _ => Vec::new(),
        })
        .collect();
    if got != want {
        return fail(Code::RootDict, "the dictionary is not its source's key set");
    }
    Ok(())
}

// ------------------------------------------------------------------ draws

/// `u(label) = SHA-256(nonce ‖ id ‖ UTF-8(label))`, read big-endian (9.2).
fn u(nonce: &[u8; 32], id: &[u8; 32], label: &str) -> [u8; 32] {
    let mut b = nonce.to_vec();
    b.extend(id);
    b.extend(label.as_bytes());
    sha256(&b)
}

fn modulo(h: &[u8; 32], m: u64) -> u64 {
    h.iter().fold(0u128, |r, &b| (r * 256 + u128::from(b)) % u128::from(m)) as u64
}

/// What a draw by cell gives (9.2, E14): the distinct indices drawn, in the order drawn, and
/// `tries`, the number of labels used (`t = 0 .. tries - 1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellDraw {
    /// The distinct indices, in the order drawn.
    pub indices: Vec<u64>,
    /// The labels used.
    pub tries: u64,
}

/// What a draw by value or by size gives (E12): the weighted draw, or, when the total magnitude is
/// 0 and so nothing can be weighted, the draw by cell instead (`None` when `n >= size`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drawn<T> {
    /// The draw weighted by `|v|`.
    Weighted(T),
    /// 9.2's draw by cell, in place of a weighted draw that has nothing to weight by.
    ByCell(Option<CellDraw>),
}

/// 9.2: the draw by cell. `x_t = u(f ‖ "#" ‖ t) mod size`, for `t = 0, 1, ...`; an index already
/// drawn is skipped; it stops at the first `t` that brings it to `n` distinct indices, or after
/// `50 n` tries. `n` must be below `size` (E14): for `n >= size`, and so for `size` 0, it is
/// `None`, since the auditor checks every cell and draws nothing.
pub fn draw_by_cell(nonce: &[u8; 32], object_id: &[u8; 32], function: &str, size: u64, n: u64) -> Option<CellDraw> {
    if n >= size {
        return None;
    }
    let mut got: Vec<u64> = Vec::new();
    let cap = n.saturating_mul(50);
    let mut t = 0u64;
    while (got.len() as u64) < n && t < cap {
        let x = modulo(&u(nonce, object_id, &format!("{function}#{t}")), size);
        t += 1;
        if !got.contains(&x) {
            got.push(x);
        }
    }
    Some(CellDraw { indices: got, tries: t })
}

/// The cumulative `|v|` of a function's cells, to pick one in proportion to its magnitude.
struct Cumulative {
    index: Vec<u64>,
    prefix: Vec<Dec>,
}

impl Cumulative {
    /// `None` when the cells total 0 (or there are none): nothing to weight by (E12).
    fn new(cells: &[(u64, &str)]) -> RootResult<Option<Cumulative>> {
        let (mut index, mut prefix, mut acc) = (Vec::new(), Vec::new(), Dec::ZERO);
        for (i, v) in cells {
            acc = acc.add(&cell_number(v)?.abs()).ok_or_else(wide)?;
            index.push(*i);
            prefix.push(acc);
        }
        match prefix.last() {
            Some(a) if !a.is_zero() => Ok(Some(Cumulative { index, prefix })),
            _ => Ok(None),
        }
    }

    /// `u · A < acc · 2^256`, exactly: `x = u / 2^256 × A` falls below the cumulative `acc`.
    fn below(&self, h: &[u8; 32], acc: &Dec) -> RootResult<bool> {
        let total = self.prefix[self.prefix.len() - 1];
        if acc.is_zero() {
            return Ok(false);
        }
        let e = total.exp().min(acc.exp());
        let left = Mag::from_be_bytes(h).checked_mul(&total.mag()).and_then(|m| m.mul_pow10((total.exp() - e) as u64));
        let right = acc.mag().checked_mul(&Mag::two_pow_256()).and_then(|m| m.mul_pow10((acc.exp() - e) as u64));
        match (left, right) {
            (Some(l), Some(r)) => Ok(l.cmp_mag(&r) == Ordering::Less),
            _ => Err(wide()),
        }
    }

    /// The index of the first cell whose cumulative `|v|` is above `x`.
    fn pick(&self, h: &[u8; 32]) -> RootResult<u64> {
        let (mut lo, mut hi) = (0usize, self.prefix.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.below(h, &self.prefix[mid])? {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        Ok(self.index[lo.min(self.index.len() - 1)])
    }
}

/// 9.3: the draw by committed value. `x = u(f ‖ "#value#" ‖ t) / 2^256 × A_f`, exactly, picks the
/// first cell, in index order, whose cumulative `|v|` exceeds it (E13): a cell of 0 is never
/// drawn. `cells` is every cell of `function` as `(index, value)`, in index order. When `A_f` is 0
/// there is no value draw (E12): it is 9.2's draw by cell over the `cells.len()` cells, with the
/// same `n`.
pub fn draw_by_value(
    nonce: &[u8; 32],
    object_id: &[u8; 32],
    function: &str,
    cells: &[(u64, &str)],
    n: u64,
) -> RootResult<Drawn<Vec<u64>>> {
    let Some(c) = Cumulative::new(cells)? else {
        return Ok(Drawn::ByCell(draw_by_cell(nonce, object_id, function, cells.len() as u64, n)));
    };
    let picked: RootResult<Vec<u64>> =
        (0..n).map(|t| c.pick(&u(nonce, object_id, &format!("{function}#value#{t}")))).collect();
    picked.map(Drawn::Weighted)
}

/// One draw by size (9.4): the size column's cell, the candidate's code among the other groups,
/// and the drawn cell's index in the function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SizeDraw {
    /// The index of the size column's cell drawn by its `|v|`.
    pub size_index: u64,
    /// The code of the candidate among the function's other groups.
    pub other_code: u64,
    /// The drawn cell's index, combined by 5.3 in the function's group order.
    pub index: u64,
}

/// 9.4: the draw by size for a sum function `entry` with its size column `size_entry`, whose
/// cells are `size_cells` as `(index, value)` in index order. The label is the entry's `function`.
pub fn draw_by_size(
    nonce: &[u8; 32],
    object_id: &[u8; 32],
    entry: &Value,
    size_entry: &Value,
    size_cells: &[(u64, &str)],
    n: u64,
) -> RootResult<Drawn<Vec<SizeDraw>>> {
    let kind = st(entry, "function");
    let k = size_keys(entry);
    if k.is_empty() {
        return manifest("the entry has no size_keys");
    }
    let widths = |e: &Value| groups_of(e).iter().map(check_group).collect::<RootResult<Vec<u64>>>();
    let (fw, sw) = (widths(entry)?, widths(size_entry)?);
    let touches = |g: &Value| matches!(g.get("keys"), Some(Value::Array(ks)) if ks.iter().any(|x| x.as_str().is_some_and(|x| k.contains(&x))));
    let other: Vec<usize> = (0..fw.len()).filter(|&i| !touches(&groups_of(entry)[i])).collect();
    let other_widths: Vec<u64> = other.iter().map(|&i| fw[i]).collect();
    let n_other = other_widths.iter().try_fold(1u64, |a, &w| a.checked_mul(w));
    let Some(n_other) = n_other else {
        return manifest("the other groups are wider than 2^64");
    };
    let Some(c) = Cumulative::new(size_cells)? else {
        return Ok(Drawn::ByCell(draw_by_cell(nonce, object_id, kind, num(entry, "size"), n)));
    };
    let size_groups: Vec<Vec<u8>> = groups_of(size_entry).iter().map(Value::to_jcs).collect();
    let draws: RootResult<Vec<SizeDraw>> = (0..n)
        .map(|t| {
            let size_index = c.pick(&u(nonce, object_id, &format!("{kind}#size#{t}")))?;
            let scodes = unradix(size_index, &sw);
            let other_code = modulo(&u(nonce, object_id, &format!("{kind}#size#{t}#row")), n_other.max(1));
            let mut oc = unradix(other_code, &other_widths).into_iter();
            let mut codes = Vec::new();
            for g in groups_of(entry) {
                if touches(g) {
                    let Some(at) = size_groups.iter().position(|s| *s == g.to_jcs()) else {
                        return manifest("a size group of the function is not in the size column");
                    };
                    codes.push(scodes[at]);
                } else {
                    codes.push(oc.next().unwrap_or(0));
                }
            }
            Ok(SizeDraw { size_index, other_code, index: radix(&codes, &fw)? })
        })
        .collect();
    draws.map(Drawn::Weighted)
}

/// 9.5: the draws needed to find a share `s` of misstated size with confidence `1 - alpha`:
/// `ceil(ln alpha / ln(1 - s))`.
pub fn draws_needed(alpha: f64, s: f64) -> u64 {
    (alpha.ln() / (1.0 - s).ln()).ceil() as u64
}
