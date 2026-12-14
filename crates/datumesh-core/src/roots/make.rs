//! The maker of result roots (draft 4.3.2), behind the cargo features `roots` and `sign`.
//!
//! A plain maker: it holds every cell in memory and builds once. A [`Sealer`] takes the job
//! (8.3), the layout of each function (5.1 to 5.4), every cell, and the outputs (5.5); `seal`
//! sorts the cells into their places (5.3), derives the dictionaries (5.2), builds the entries,
//! the part trees, the top tree and the signed object (6, 8), and then checks what it made with
//! the verifier's own whole-manifest check (9.7). A [`SealedRoot`] gives a receipt (9.1) for any
//! cell.
//!
//! Everything the verifier computes the maker computes with the verifier's functions: the typed
//! values and leaves, the forms, the places, the trees, the entry hash and the signature.
//!
//! The maker holds no publisher key document, so it cannot check the signature of an input
//! cell's receipt (9.1 step 7): it checks the rest of that step (the receipt is the cell's, is
//! not a withdrawal, and is not after `asof` or `issued`).

use super::form::{
    check_group, check_job, check_output, declared_keys, dictionary_root, dictionary_shape, entry_widths, key_cmp,
    manifest, radix, regular_group, Regular,
};
use super::num::{Dec, MAX_TEXT};
use super::object::{result_licence, sign_object};
use super::tree::{mth, plain_node, sum_node, SumTriple};
use super::value::{cell_leaf, check_value};
use super::verify::{check_sources, entry_hash, input_cell, key_codes, plain_top_leaf, sum_top_leaf, Known};
use super::{
    check_manifest, fail, Code, Held, RootError, RootResult, LARGEST_DICTIONARY, VERSION, WHOLE_KEY_SET_MEMBER,
};
use crate::json::Value;
use crate::lexical::to_hex;
use crate::{sha256, Keys, SigningKey};
use core::cmp::Ordering;

fn text(s: &str) -> Value {
    Value::String(s.to_string())
}

fn object(members: Vec<(&str, Value)>) -> Value {
    Value::Object(members.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn strings(list: &[String]) -> Value {
    Value::Array(list.iter().map(|s| text(s)).collect())
}

fn st<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn num(v: &Value, k: &str) -> u64 {
    st(v, k).parse().unwrap_or(0)
}

fn with_member(v: &Value, name: &str, new: Value) -> Value {
    let mut ms = v.as_object().map(<[_]>::to_vec).unwrap_or_default();
    match ms.iter_mut().find(|(k, _)| k == name) {
        Some(slot) => slot.1 = new,
        None => ms.push((name.to_string(), new)),
    }
    Value::Object(ms)
}

// ------------------------------------------------------------------ layouts

#[derive(Clone, Debug)]
enum Kind {
    Regular { ty: String, lo: String, hi: String, step: String },
    Dictionary { types: Vec<String>, from: String, from_keys: Vec<String>, entries: Option<Vec<Vec<Value>>> },
}

/// One group of a function (5.1, 5.2).
#[derive(Clone, Debug)]
pub struct Group {
    keys: Vec<String>,
    kind: Kind,
}

impl Group {
    /// A regular range of one key position.
    pub fn regular(key: &str, ty: &str, lo: &str, hi: &str, step: &str) -> Group {
        Group {
            keys: vec![key.to_string()],
            kind: Kind::Regular { ty: ty.into(), lo: lo.into(), hi: hi.into(), step: step.into() },
        }
    }

    /// A dictionary group. Its entries are, unless [`Group::with_entries`] gives them, the
    /// distinct tuples of `from_keys` over the cells of `from_function`, in key order (5.2).
    pub fn dictionary(keys: &[&str], types: &[&str], from_function: &str, from_keys: &[&str]) -> Group {
        let own = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        Group {
            keys: own(keys),
            kind: Kind::Dictionary {
                types: own(types),
                from: from_function.into(),
                from_keys: own(from_keys),
                entries: None,
            },
        }
    }

    /// States the dictionary's entries instead of deriving them. No effect on a regular range.
    pub fn with_entries(mut self, list: Vec<Vec<Value>>) -> Group {
        if let Kind::Dictionary { entries, .. } = &mut self.kind {
            *entries = Some(list);
        }
        self
    }

    /// The group as an entry states it. A dictionary gives its `root` and its number of entries.
    fn value(&self, dictionary: Option<(&[u8; 32], usize)>) -> Value {
        match &self.kind {
            Kind::Regular { ty, lo, hi, step } => object(vec![
                ("keys", strings(&self.keys)),
                ("regular", object(vec![("lo", text(lo)), ("hi", text(hi)), ("step", text(step))])),
                ("type", text(ty)),
            ]),
            Kind::Dictionary { types, from, from_keys, .. } => {
                let (root, n) = dictionary.unwrap_or((&[0; 32], 1));
                object(vec![
                    (
                        "dictionary",
                        object(vec![
                            ("entries", text(&n.to_string())),
                            ("from", object(vec![("function", text(from)), ("keys", strings(from_keys))])),
                            ("root", text(&to_hex(root))),
                            ("types", strings(types)),
                        ]),
                    ),
                    ("keys", strings(&self.keys)),
                ])
            }
        }
    }
}

/// The layout of one function: its value type, its tree, its groups and what its entry claims
/// (5.4).
#[derive(Clone, Debug)]
pub struct Function {
    ty: String,
    sum: bool,
    groups: Vec<Group>,
    size_column: Option<(String, Vec<String>)>,
    all_rows_traced: bool,
}

impl Function {
    /// A plain tree of cells of type `ty`.
    pub fn new(ty: &str) -> Function {
        Function { ty: ty.into(), sum: false, groups: Vec::new(), size_column: None, all_rows_traced: false }
    }

    /// A sum tree (`number` or `integer` only).
    pub fn sum_tree(mut self) -> Function {
        self.sum = true;
        self
    }

    /// The next group, in the entry's order.
    pub fn group(mut self, g: Group) -> Function {
        self.groups.push(g);
        self
    }

    /// The input function the draw by size uses, and its keys (5.4).
    pub fn size_column(mut self, function: &str, keys: &[&str]) -> Function {
        self.size_column = Some((function.to_string(), keys.iter().map(|s| s.to_string()).collect()));
        self
    }

    /// The claim `all_rows_traced`, on an input function.
    pub fn all_rows_traced(mut self) -> Function {
        self.all_rows_traced = true;
        self
    }

    #[allow(clippy::too_many_arguments)]
    fn entry(
        &self,
        job_fn: (&str, &str, &str),
        groups: Vec<Value>,
        base: u64,
        size: u64,
        parts: u64,
        sums: (&str, &str),
    ) -> Value {
        let (name, fn_hash, role) = job_fn;
        let mut m = vec![
            ("base", text(&base.to_string())),
            ("fn_hash", text(fn_hash)),
            ("function", text(name)),
            ("groups", Value::Array(groups)),
            ("parts", text(&parts.to_string())),
            ("role", text(role)),
            ("size", text(&size.to_string())),
            ("tree", text(if self.sum { "sum" } else { "plain" })),
            ("type", text(&self.ty)),
        ];
        if self.sum {
            m.push(("sum", text(sums.0)));
            m.push(("abs_sum", text(sums.1)));
            if let Some((f, keys)) = &self.size_column {
                m.push(("size_column", text(f)));
                m.push(("size_keys", strings(keys)));
            }
        } else if let Some((f, keys)) = &self.size_column {
            // A plain tree with a size column is a form fault; the verifier's check says so.
            m.push(("size_column", text(f)));
            m.push(("size_keys", strings(keys)));
        }
        if self.all_rows_traced {
            m.push((WHOLE_KEY_SET_MEMBER, Value::Bool(true)));
        }
        object(m)
    }
}

// ------------------------------------------------------------------ the sealer

/// A function the maker has been given the layout of.
/// A dictionary's entries with their root.
type Given = Option<(Vec<Value>, [u8; 32])>;

#[derive(Debug)]
struct Plan {
    layout: Function,
    /// The entry as far as the layout knows it: the checks of `function` run on it.
    entry0: Value,
    /// `(name, type)` of every key position, in the entry's group order.
    declared: Vec<(String, String)>,
    /// For each group, the entries a dictionary group was given, with their root.
    given: Vec<Given>,
    role_input: bool,
}

/// One cell: its arguments in the entry's key order, its value, its input receipt and its leaf.
#[derive(Debug)]
struct Cell {
    args: Vec<Value>,
    value: Value,
    receipt: Option<Value>,
    leaf: [u8; 32],
}

/// One result being built; consumed by [`Sealer::seal`].
#[derive(Debug)]
pub struct Sealer {
    job: Value,
    host: String,
    key: SigningKey,
    part_bits: u8,
    licence: String,
    plans: Vec<Option<Plan>>,
    cells: Vec<Vec<Cell>>,
    outputs: Vec<Value>,
    licences: Vec<String>,
}

fn job_functions(job: &Value) -> &[Value] {
    match job.get("functions") {
        Some(Value::Array(f)) => f,
        _ => &[],
    }
}

impl Sealer {
    /// `job` is the job of 8.3 (with `asof`, `functions`, `outputs` and `arithmetic`). A
    /// `inputs_root` it carries is ignored: the maker computes it (6.3). `host` is the first
    /// party's host, which `computed_by` names with the key's id. Defaults: `part_bits` 16, own
    /// licence `CC0-1.0`.
    pub fn new(job: Value, host: &str, key: SigningKey) -> Sealer {
        let job =
            if job.as_object().is_some() { with_member(&job, "inputs_root", text(&to_hex(&sha256(b"")))) } else { job };
        let n = job_functions(&job).len();
        Sealer {
            job,
            host: host.to_string(),
            key,
            part_bits: 16,
            licence: "CC0-1.0".to_string(),
            plans: (0..n).map(|_| None).collect(),
            cells: (0..n).map(|_| Vec::new()).collect(),
            outputs: Vec::new(),
            licences: Vec::new(),
        }
    }

    /// `log2` of the part size `P` (8). Past 32 is refused by `function` and `seal`.
    pub fn part_bits(mut self, bits: u8) -> Sealer {
        self.part_bits = bits;
        self
    }

    /// The first party's own licence, for a result with no input licence (8.4).
    pub fn own_licence(mut self, licence: &str) -> Sealer {
        self.licence = licence.to_string();
        self
    }

    fn index_of(&self, name: &str) -> RootResult<usize> {
        match job_functions(&self.job).iter().position(|f| st(f, "name") == name) {
            Some(i) => Ok(i),
            None => manifest("the function is not one of the job's"),
        }
    }

    /// The layout of one function of the job (by its name). Refuses at once what a verifier's
    /// form check of the entry refuses, and a dictionary past 5.6.
    pub fn function(&mut self, name: &str, layout: Function) -> RootResult<()> {
        let at = self.index_of(name)?;
        if self.plans[at].is_some() {
            return manifest("a function is given once");
        }
        if self.part_bits > 32 {
            return manifest("part_bits is at most 32");
        }
        let jf = &job_functions(&self.job)[at];
        let (fn_hash, role) = (st(jf, "fn_hash").to_string(), st(jf, "role").to_string());
        let mut given = Vec::new();
        let mut groups = Vec::new();
        for g in &layout.groups {
            let mut stated = None;
            if let Kind::Dictionary { types, entries: Some(list), .. } = &g.kind {
                // The descriptor's form first (a count past 5.6 is E_ROOT_DICT there), then 5.2.
                check_group(&g.value(Some((&[0; 32], list.len()))))?;
                let types: Vec<&str> = types.iter().map(String::as_str).collect();
                let v = Value::Array(list.iter().map(|e| Value::Array(e.clone())).collect());
                let checked = dictionary_shape(list.len() as u64, &types, &v)?;
                stated = Some((checked.to_vec(), dictionary_root(&types, checked)?));
            }
            groups.push(match &stated {
                Some((list, root)) => g.value(Some((root, list.len()))),
                None => g.value(None),
            });
            given.push(stated);
        }
        let widths = groups.iter().map(check_group).collect::<RootResult<Vec<u64>>>()?;
        let size = widths.iter().try_fold(1u128, |a, &w| a.checked_mul(u128::from(w)));
        let Some(size) = size.and_then(|s| u64::try_from(s).ok()) else {
            return manifest("size is the product of the widths, below 2^64");
        };
        let parts = size.div_ceil(1u64 << self.part_bits);
        let entry0 = layout.entry((name, &fn_hash, &role), groups, 0, size, parts, ("0", "0"));
        entry_widths(&entry0, u32::from(self.part_bits))?;
        check_sources(&self.job, &entry0)?;
        let declared = declared_keys(&entry0);
        self.plans[at] = Some(Plan { layout, entry0, declared, given, role_input: role == "input" });
        Ok(())
    }

    /// One cell. `args` are (name, value as the JSON the receipt carries). `receipt` is the
    /// publisher's signed receipt, for an input function's cell and only there. Any order of
    /// cells gives the same root.
    pub fn cell(
        &mut self,
        function: &str,
        args: &[(&str, Value)],
        value: Value,
        receipt: Option<Value>,
    ) -> RootResult<()> {
        let at = self.index_of(function)?;
        let Some(plan) = self.plans[at].as_ref() else {
            return manifest("a cell of a function with no layout");
        };
        if args.len() != plan.declared.len() {
            return fail(Code::RootPlace, "the arguments are not exactly the entry's keys");
        }
        let mut ordered = Vec::with_capacity(args.len());
        for (name, _) in &plan.declared {
            match args.iter().find(|(n, _)| n == name) {
                Some((_, v)) => ordered.push(v.clone()),
                None => return fail(Code::RootPlace, "the arguments are not exactly the entry's keys"),
            }
        }
        for ((_, ty), v) in plan.declared.iter().zip(&ordered) {
            check_value(ty, v)?;
        }
        check_value(&plan.layout.ty, &value)?;
        let typed: Vec<(&str, &str, &Value)> =
            plan.declared.iter().zip(&ordered).map(|((n, t), v)| (n.as_str(), t.as_str(), v)).collect();
        let leaf = if plan.role_input {
            let Some(rc) = receipt.as_ref().filter(|rc| rc.get("computed_by").and_then(Value::as_str).is_some()) else {
                return fail(Code::RootPath, "an input cell needs its publisher's receipt");
            };
            let r = object(vec![("type", text(&plan.layout.ty)), ("value", value.clone())]);
            let leaf = input_cell(&plan.entry0, &r, &typed, rc, &rc.to_jcs(), st(&self.job, "asof"), None)?;
            let licence = st(rc, "licence").to_string();
            if !self.licences.contains(&licence) {
                self.licences.push(licence);
            }
            leaf
        } else {
            if receipt.is_some() {
                return fail(Code::RootPath, "a computed cell carries no publisher's receipt");
            }
            cell_leaf(function, &arg_list(&typed), &plan.layout.ty, &value)?
        };
        self.cells[at].push(Cell { args: ordered, value, receipt, leaf });
        Ok(())
    }

    /// An output entry (5.5), as `{"output", "reads", "role"}`, in the job's order of labels.
    pub fn output(&mut self, entry: Value) -> RootResult<()> {
        check_output(&entry)?;
        self.outputs.push(entry);
        Ok(())
    }

    /// Builds the manifest, the trees and the object; signs; `issued` is the time of signing.
    /// Refuses what a verifier would refuse of the result.
    pub fn seal(mut self, issued: &str) -> RootResult<SealedRoot> {
        check_job(&self.job)?;
        let fs: Vec<(String, String, String)> = job_functions(&self.job)
            .iter()
            .map(|f| (st(f, "name").to_string(), st(f, "fn_hash").to_string(), st(f, "role").to_string()))
            .collect();
        if self.plans.iter().any(Option::is_none) {
            return manifest("a function of the job has no layout");
        }
        let labels: Vec<&str> = match self.job.get("outputs") {
            Some(Value::Array(o)) => o.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        if labels.len() != self.outputs.len() || labels.iter().zip(&self.outputs).any(|(l, o)| st(o, "output") != *l) {
            return manifest("the outputs are not the job's, in its order");
        }
        let bits = u32::from(self.part_bits);
        if bits > 32 {
            return manifest("part_bits is at most 32");
        }
        let p = 1u64 << bits;
        let plans: Vec<&Plan> = self.plans.iter().flatten().collect();

        // 5.2: the dictionaries, from the cells of their sources, before any cell is placed.
        let mut lists: Vec<Vec<Given>> = Vec::new();
        let mut dictionaries: Vec<(String, Value)> = Vec::new();
        for (i, plan) in plans.iter().enumerate() {
            let mut per_group = Vec::new();
            for (gi, g) in plan.layout.groups.iter().enumerate() {
                let Kind::Dictionary { types, from, from_keys, .. } = &g.kind else {
                    per_group.push(None);
                    continue;
                };
                let found = match &plan.given[gi] {
                    Some(g) => g.clone(),
                    None => {
                        let derived = self.derive(&fs[i].0, from, from_keys, types)?;
                        let ty: Vec<&str> = types.iter().map(String::as_str).collect();
                        let v = Value::Array(derived.iter().map(|e| Value::Array(e.clone())).collect());
                        let checked = dictionary_shape(derived.len() as u64, &ty, &v)?;
                        (checked.to_vec(), dictionary_root(&ty, checked)?)
                    }
                };
                let root = to_hex(&found.1);
                if !dictionaries.iter().any(|(r, _)| *r == root) {
                    dictionaries.push((root, Value::Array(found.0.clone())));
                }
                per_group.push(Some(found));
            }
            lists.push(per_group);
        }

        // 5.3, 6: places, part trees, entries, top leaves.
        let mut entries: Vec<Value> = Vec::new();
        let mut tops: Vec<[u8; 32]> = Vec::new();
        let mut made: Vec<Made> = Vec::new();
        let (mut base, mut total_cells, mut input_parts) = (0u64, 0u64, 0usize);
        let all_cells = std::mem::take(&mut self.cells);
        for (i, mut cells) in all_cells.into_iter().enumerate() {
            let plan = plans[i];
            let groups: Vec<Value> = plan
                .layout
                .groups
                .iter()
                .zip(&lists[i])
                .map(|(g, l)| g.value(l.as_ref().map(|(list, root)| (root, list.len()))))
                .collect();
            let widths = groups.iter().map(check_group).collect::<RootResult<Vec<u64>>>()?;
            let size = widths.iter().try_fold(1u128, |a, &w| a.checked_mul(u128::from(w)));
            let Some(size) = size.and_then(|s| u64::try_from(s).ok()) else {
                return manifest("size is the product of the widths, below 2^64");
            };
            // The place of each cell.
            let placers = groups
                .iter()
                .zip(&lists[i])
                .map(|(g, l)| match l {
                    Some((list, _)) => Ok(Placer::Dictionary(list, dictionary_types(g))),
                    None => regular_group(g).map(|r| Placer::Regular(Box::new(r))),
                })
                .collect::<RootResult<Vec<Placer>>>()?;
            let mut placed: Vec<(u64, Cell)> = Vec::with_capacity(cells.len());
            for c in cells.drain(..) {
                let (mut codes, mut at) = (Vec::with_capacity(placers.len()), 0usize);
                for pl in &placers {
                    match pl {
                        Placer::Regular(reg) => {
                            let a = c.args[at].as_str().unwrap_or("");
                            match reg.code_of(a)? {
                                Some(code) => codes.push(code),
                                None => return fail(Code::RootPlace, "an argument is off its range"),
                            }
                            at += 1;
                        }
                        Placer::Dictionary(list, types) => {
                            let tuple = &c.args[at..at + types.len()];
                            let found = list.binary_search_by(|e| compare(types, e, tuple));
                            match found {
                                Ok(code) => codes.push(code as u64),
                                Err(_) => return fail(Code::RootPlace, "a key is not in its dictionary"),
                            }
                            at += types.len();
                        }
                    }
                }
                placed.push((radix(&codes, &widths)?, c));
            }
            placed.sort_unstable_by_key(|(index, _)| *index);
            if placed.windows(2).any(|w| w[0].0 == w[1].0) {
                return fail(Code::RootPlace, "two cells for one place");
            }
            if placed.len() as u64 != size {
                return manifest(format!(
                    "{} has {} cells of {size}: a function is dense (5.3)",
                    fs[i].0,
                    placed.len()
                ));
            }
            // The part trees.
            let parts = size.div_ceil(p);
            let mut roots: Vec<([u8; 32], Option<SumTriple>)> = Vec::new();
            let (mut s_total, mut a_total) = (Dec::ZERO, Dec::ZERO);
            for j in 0..parts {
                let (lo, hi) = ((j * p) as usize, (size.min((j + 1) * p)) as usize);
                if plan.layout.sum {
                    let triples = placed[lo..hi]
                        .iter()
                        .map(|(_, c)| SumTriple::leaf(c.leaf, c.value.as_str().unwrap_or("")))
                        .collect::<RootResult<Vec<_>>>()?;
                    let top = sum_root(triples)?;
                    let (s, a) = top.parts();
                    let wide = || RootError::new(Code::RootSum, "", "a sum wider than the type");
                    s_total = s_total.add(s).ok_or_else(wide)?;
                    a_total = a_total.add(a).ok_or_else(wide)?;
                    roots.push((top.h(), Some(top)));
                } else {
                    let leaves: Vec<[u8; 32]> = placed[lo..hi].iter().map(|(_, c)| c.leaf).collect();
                    roots.push((mth(&leaves)?, None));
                }
            }
            let (s_text, a_text) = (s_total.to_text(), a_total.to_text());
            if s_text.len() > MAX_TEXT || a_text.len() > MAX_TEXT {
                return fail(Code::RootSum, "a function's sum past 300 characters");
            }
            let entry =
                plan.layout.entry((&fs[i].0, &fs[i].1, &fs[i].2), groups, base, size, parts, (&s_text, &a_text));
            entry_widths(&entry, bits)?;
            check_sources(&self.job, &entry)?;
            let eh = entry_hash(&entry);
            for (j, (h, triple)) in roots.iter().enumerate() {
                tops.push(match triple {
                    Some(t) => sum_top_leaf(&eh, j as u32, t)?,
                    None => plain_top_leaf(&eh, j as u32, h),
                });
            }
            if fs[i].2 == "input" {
                input_parts += parts as usize;
            }
            base += parts;
            total_cells += size;
            entries.push(entry);
            made.push(Made { cells: placed.into_iter().map(|(_, c)| c).collect() });
        }
        entries.extend(self.outputs.iter().cloned());

        // 6.3, 8.3, 8.4: the roots, the job, the licence.
        let hashes: Vec<[u8; 32]> = entries.iter().map(entry_hash).collect();
        let inputs_root = if input_parts == 0 { sha256(b"") } else { mth(&tops[..input_parts])? };
        let job = with_member(&self.job, "inputs_root", text(&to_hex(&inputs_root)));
        let mut keys = Keys::new();
        keys.insert_response(&self.host, 200, Some(&key_document(&self.host, &self.key).to_jcs()));
        let licences: Vec<&str> = self.licences.iter().map(String::as_str).collect();
        let licence = result_licence(&job, &licences, &keys, issued, &self.licence)?;

        // 8: the object, signed as the verifier checks it.
        let unsigned = object(vec![
            ("version", text(VERSION)),
            ("kind", text("result")),
            ("job", text(&to_hex(&sha256(&job.to_jcs())))),
            ("manifest_root", text(&to_hex(&mth(&hashes)?))),
            ("root", text(&to_hex(&mth(&tops)?))),
            ("inputs_root", text(&to_hex(&inputs_root))),
            ("asof", text(st(&job, "asof"))),
            ("issued", text(issued)),
            ("computed_by", text(&format!("{}#{}", self.host, self.key.key_id()))),
            ("licence", text(&licence)),
            ("arithmetic", text(st(&job, "arithmetic"))),
            ("cells", text(&total_cells.to_string())),
            ("entries", text(&entries.len().to_string())),
            ("parts", text(&base.to_string())),
            ("part_bits", text(&self.part_bits.to_string())),
        ]);
        let sig = sign_object(&unsigned, &self.key)?;
        let signed = with_member(&unsigned, "sig", text(&sig));
        // What was made is what a verifier of the whole manifest takes (9.7).
        let held = Held::new(&signed, &job, &keys);
        let id = check_manifest(&held, &Value::Array(entries.clone()), Some(&tops))?;
        Ok(SealedRoot {
            object: signed,
            job,
            entries,
            tops,
            dictionaries: Value::Object(dictionaries),
            keys,
            id,
            part_bits: bits,
            hashes,
            made,
            known: Known::default(),
        })
    }

    /// 5.2: the distinct tuples of `from_keys` over the cells of `from`, in key order.
    fn derive(
        &self,
        function: &str,
        from: &str,
        from_keys: &[String],
        types: &[String],
    ) -> RootResult<Vec<Vec<Value>>> {
        let fi = match job_functions(&self.job).iter().position(|f| st(f, "name") == from) {
            Some(fi) => fi,
            None => return manifest(format!("{function}: a dictionary's source is not a function of the job")),
        };
        let Some(source) = &self.plans[fi] else {
            return manifest(format!("{function}: a dictionary's source has no layout"));
        };
        let mut at = Vec::new();
        for k in from_keys {
            match source.declared.iter().position(|(n, _)| n == k) {
                Some(p) => at.push(p),
                None => {
                    return manifest(format!("{function}: a dictionary's from.keys are not arguments of its source"))
                }
            }
        }
        let ty: Vec<&str> = types.iter().map(String::as_str).collect();
        let mut tuples: Vec<Vec<Value>> =
            self.cells[fi].iter().map(|c| at.iter().map(|&p| c.args[p].clone()).collect()).collect();
        // A value that is not of its type fails its lexical check here, before it is ordered.
        for t in &tuples {
            for (ty, v) in ty.iter().zip(t) {
                check_value(ty, v)?;
            }
        }
        tuples.sort_by(|a, b| compare(&ty, a, b));
        tuples.dedup_by(|a, b| compare(&ty, a, b) == Ordering::Equal);
        if tuples.len() as u64 > u64::from(LARGEST_DICTIONARY) {
            return fail(Code::RootDict, format!("{function}: a dictionary of more than 65,536 entries is refused"));
        }
        if tuples.is_empty() {
            return manifest(format!("{function}: a dictionary has at least one entry"));
        }
        Ok(tuples)
    }
}

enum Placer<'a> {
    Regular(Box<Regular<'a>>),
    Dictionary(&'a [Value], Vec<&'a str>),
}

fn dictionary_types(group: &Value) -> Vec<&str> {
    match group.get("dictionary").and_then(|d| d.get("types")) {
        Some(Value::Array(t)) => t.iter().filter_map(Value::as_str).collect(),
        _ => Vec::new(),
    }
}

/// The order of two tuples, position by position (5.2). `a` is a dictionary entry or a tuple.
fn compare<A: AsTuple + ?Sized, B: AsTuple + ?Sized>(types: &[impl AsRef<str>], a: &A, b: &B) -> Ordering {
    types
        .iter()
        .zip(a.items().iter().zip(b.items()))
        .map(|(t, (x, y))| key_cmp(t.as_ref(), x, y))
        .find(|o| *o != Ordering::Equal)
        .unwrap_or(Ordering::Equal)
}

trait AsTuple {
    fn items(&self) -> &[Value];
}

impl AsTuple for Value {
    fn items(&self) -> &[Value] {
        match self {
            Value::Array(a) => a,
            _ => &[],
        }
    }
}

impl AsTuple for [Value] {
    fn items(&self) -> &[Value] {
        self
    }
}

impl AsTuple for Vec<Value> {
    fn items(&self) -> &[Value] {
        self
    }
}

fn sum_root(mut level: Vec<SumTriple>) -> RootResult<SumTriple> {
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|c| if let [l, r] = c { sum_node(l, r) } else { Ok(c[0].clone()) })
            .collect::<RootResult<Vec<_>>>()?;
    }
    Ok(level.swap_remove(0))
}

fn arg_list(typed: &[(&str, &str, &Value)]) -> Value {
    Value::Array(
        typed
            .iter()
            .map(|(n, t, v)| object(vec![("name", text(n)), ("type", text(t)), ("value", (*v).clone())]))
            .collect(),
    )
}

fn key_document(host: &str, k: &SigningKey) -> Value {
    object(vec![
        ("host", text(host)),
        (
            "keys",
            Value::Array(vec![object(vec![
                ("alg", text("ed25519")),
                ("id", text(k.key_id())),
                ("public", text(&to_hex(&k.public_key()))),
                ("valid_from", text("2020-01-01T00:00:00.000000Z")),
            ])]),
        ),
        ("proto", text("datumesh/1")),
    ])
}

// ------------------------------------------------------------------ the sealed root

/// What a function keeps after sealing: its cells, in the order of their indices.
#[derive(Debug)]
struct Made {
    cells: Vec<Cell>,
}

/// The signed root object and everything the receipts need.
#[derive(Debug)]
pub struct SealedRoot {
    object: Value,
    job: Value,
    entries: Vec<Value>,
    tops: Vec<[u8; 32]>,
    dictionaries: Value,
    keys: Keys,
    id: String,
    part_bits: u32,
    hashes: Vec<[u8; 32]>,
    made: Vec<Made>,
    known: Known,
}

/// All the levels of a tree, leaves first, in MTH's shape (an odd node is carried up).
fn levels<T: Clone>(leaves: Vec<T>, combine: &dyn Fn(&T, &T) -> RootResult<T>) -> RootResult<Vec<Vec<T>>> {
    let mut all = vec![leaves];
    while all.last().is_some_and(|l| l.len() > 1) {
        let next = all
            .last()
            .map_or(&[][..], Vec::as_slice)
            .chunks(2)
            .map(|c| if let [l, r] = c { combine(l, r) } else { Ok(c[0].clone()) })
            .collect::<RootResult<Vec<_>>>()?;
        all.push(next);
    }
    Ok(all)
}

/// RFC 9162 2.1.3.1's inclusion path of the leaf at `index`, from the levels of its tree.
fn path_of<T: Clone>(all: &[Vec<T>], mut index: usize) -> Vec<T> {
    let mut path = Vec::new();
    for level in &all[..all.len().saturating_sub(1)] {
        if let Some(sibling) = level.get(index ^ 1) {
            path.push(sibling.clone());
        }
        index >>= 1;
    }
    path
}

fn hexes(path: &[[u8; 32]]) -> Value {
    Value::Array(path.iter().map(|h| text(&to_hex(h))).collect())
}

impl SealedRoot {
    /// The signed root object.
    pub fn object(&self) -> &Value {
        &self.object
    }

    /// The job, with its `inputs_root`.
    pub fn job(&self) -> &Value {
        &self.job
    }

    /// The manifest: the functions' entries, then the outputs'.
    pub fn entries(&self) -> &[Value] {
        &self.entries
    }

    /// Every top leaf, in top-position order.
    pub fn top_leaves(&self) -> &[[u8; 32]] {
        &self.tops
    }

    /// The dictionaries, `{"<root hex>": [[v, ...], ...]}`.
    pub fn dictionaries(&self) -> &Value {
        &self.dictionaries
    }

    /// The object's id (8.1), 64 hex.
    pub fn id(&self) -> String {
        self.id.clone()
    }

    /// A receipt (9.1) for the cell of `function` at `args`. A key with no place is
    /// `E_ROOT_PLACE`.
    pub fn receipt(&self, function: &str, args: &[(&str, Value)]) -> RootResult<Value> {
        let Some(fi) = (0..self.made.len()).find(|&i| st(&self.entries[i], "function") == function) else {
            return manifest("the function is not one of the job's");
        };
        let entry = &self.entries[fi];
        let declared = declared_keys(entry);
        let typed: Vec<(&str, &str, &Value)> = args
            .iter()
            .map(|(n, v)| (*n, declared.iter().find(|d| d.0 == *n).map_or("", |d| d.1.as_str()), v))
            .collect();
        for (_, t, v) in &typed {
            if !t.is_empty() {
                check_value(t, v)?;
            }
        }
        let held = Held::new(&self.object, &self.job, &self.keys).with_dictionaries(&self.dictionaries);
        let codes = key_codes(&held, Some(&self.known), entry, &typed)?;
        let index = radix(&codes, &entry_widths(entry, self.part_bits)?)?;
        let cells = &self.made[fi].cells;
        let Some(cell) = usize::try_from(index).ok().and_then(|i| cells.get(i)) else {
            return fail(Code::RootPlace, "no cell at the place");
        };
        let (p, size) = (1u64 << self.part_bits, num(entry, "size"));
        let (j, at) = (index / p, (index % p) as usize);
        let (lo, hi) = ((j * p) as usize, size.min((j + 1) * p) as usize);
        let (part_path, part_sums) = if st(entry, "tree") == "sum" {
            let triples = cells[lo..hi]
                .iter()
                .map(|c| SumTriple::leaf(c.leaf, c.value.as_str().unwrap_or("")))
                .collect::<RootResult<Vec<_>>>()?;
            let all = levels(triples, &sum_node)?;
            let path = path_of(&all, at)
                .iter()
                .map(|t| object(vec![("h", text(&to_hex(&t.h()))), ("S", text(&t.s())), ("A", text(&t.a()))]))
                .collect();
            let top = &all[all.len() - 1][0];
            (Value::Array(path), Some(object(vec![("S", text(&top.s())), ("A", text(&top.a()))])))
        } else {
            let leaves: Vec<[u8; 32]> = cells[lo..hi].iter().map(|c| c.leaf).collect();
            (hexes(&path_of(&levels(leaves, &|l, r| Ok(plain_node(l, r)))?, at)), None)
        };
        let manifest_path = path_of(&levels(self.hashes.clone(), &|l, r| Ok(plain_node(l, r)))?, fi);
        let top_at = (num(entry, "base") + j) as usize;
        let top_path = path_of(&levels(self.tops.clone(), &|l, r| Ok(plain_node(l, r)))?, top_at);
        let mut sorted = typed.clone();
        sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        let mut m = vec![
            ("function", text(function)),
            ("args", arg_list(&sorted)),
            ("type", text(st(entry, "type"))),
            ("value", cell.value.clone()),
            ("entry", entry.clone()),
            ("entry_index", text(&fi.to_string())),
            ("manifest_path", hexes(&manifest_path)),
            ("index", text(&index.to_string())),
            ("part", text(&j.to_string())),
            ("part_path", part_path),
            ("top_path", hexes(&top_path)),
        ];
        if let Some(s) = part_sums {
            m.push(("part_sums", s));
        }
        if let Some(r) = &cell.receipt {
            m.push(("receipt", r.clone()));
        }
        Ok(object(m))
    }
}
