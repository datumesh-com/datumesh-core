//! Plain trees (6.1) and sum trees (6.2), and the walk of an inclusion proof (RFC 9162 2.1.3.2).

use core::cmp::Ordering;

use super::num::{Dec, NumErr, MAX_TEXT};
use super::value::cell_number;
use super::{fail, Code, RootError, RootResult};
use crate::{sha256, ErrorCode};

/// The plain node hash, `SHA-256(0x01 ‖ l ‖ r)` (6.1).
pub(super) fn plain_node(l: &[u8; 32], r: &[u8; 32]) -> [u8; 32] {
    let mut b = [0u8; 65];
    b[0] = 0x01;
    b[1..33].copy_from_slice(l);
    b[33..].copy_from_slice(r);
    sha256(&b)
}

/// 6.1: RFC 9162 2.1.1's tree hash over leaves that are already hashes, so `MTH({d0}) = d0`.
/// An empty tree is `E_ROOT_MANIFEST`: no tree of the draft is empty.
pub fn mth(leaves: &[[u8; 32]]) -> RootResult<[u8; 32]> {
    if leaves.is_empty() {
        return fail(Code::RootManifest, "no tree is empty");
    }
    let mut level = leaves.to_vec();
    while level.len() > 1 {
        level = level.chunks(2).map(|c| if let [l, r] = c { plain_node(l, r) } else { c[0] }).collect();
    }
    Ok(level[0])
}

/// RFC 9162 2.1.3.2's walk of an inclusion proof, generic over the node. A path that is too
/// short, too long, or an index not below the size is `E_ROOT_PATH`.
pub(super) fn walk<T>(
    index: u64,
    size: u64,
    start: T,
    path: &[T],
    combine: impl Fn(&T, &T) -> RootResult<T>,
) -> RootResult<T> {
    if index >= size {
        return fail(Code::RootPath, "the index is not below the tree's size");
    }
    let (mut f, mut s) = (index, size - 1);
    let mut r = start;
    for sibling in path {
        if s == 0 {
            return fail(Code::RootPath, "the path is too long");
        }
        if f & 1 == 1 || f == s {
            r = combine(sibling, &r)?;
            while f & 1 == 0 && f != 0 {
                f >>= 1;
                s >>= 1;
            }
        } else {
            r = combine(&r, sibling)?;
        }
        f >>= 1;
        s >>= 1;
    }
    if s != 0 {
        return fail(Code::RootPath, "the path is too short");
    }
    Ok(r)
}

/// 6.1: walks an inclusion proof of a plain tree from `leaf` at `index` in a tree of `size`
/// leaves, and returns the root it reaches. `E_ROOT_PATH` for a path of the wrong length or an
/// index not below `size`.
pub fn walk_plain(index: u64, size: u64, leaf: [u8; 32], path: &[[u8; 32]]) -> RootResult<[u8; 32]> {
    walk(index, size, leaf, path, |l, r| Ok(plain_node(l, r)))
}

fn sum_err(e: NumErr) -> RootError {
    match e {
        NumErr::Grammar => RootError::new(Code::Spec(ErrorCode::CanonNumber), "", "not a canonical number"),
        NumErr::Wide => RootError::new(Code::RootSum, "", "wider than the sum type, or an exponent past i16le"),
    }
}

/// A node `(h, S, A)` of a sum tree (6.2): its hash and its exact sum and absolute sum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SumTriple {
    h: [u8; 32],
    s: Dec,
    a: Dec,
}

impl SumTriple {
    pub(super) fn from_dec(h: [u8; 32], s: Dec, a: Dec) -> RootResult<SumTriple> {
        if !s.exp_fits_i16() || !a.exp_fits_i16() || s.text_len() > MAX_TEXT || a.text_len() > MAX_TEXT {
            return fail(Code::RootSum, "a sum past 300 characters");
        }
        Ok(SumTriple { h, s, a })
    }

    pub(super) fn parts(&self) -> (&Dec, &Dec) {
        (&self.s, &self.a)
    }

    /// A triple from its hash and the canonical texts of `S` and `A`, with no length limit.
    /// `A < |S|` is accepted here and refused by [`sum_node`]. A number wider than the type,
    /// or with an exponent past `i16le`, is `E_ROOT_SUM`; one not canonical is `E_CANON_NUMBER`.
    pub fn new(h: [u8; 32], s: &str, a: &str) -> RootResult<SumTriple> {
        SumTriple::from_dec(h, Dec::parse(s).map_err(sum_err)?, Dec::parse(a).map_err(sum_err)?)
    }

    /// A leaf's triple `(leaf, v, |v|)`; `v` is a cell's number, held to SPEC 3's limits.
    pub fn leaf(leaf: [u8; 32], value: &str) -> RootResult<SumTriple> {
        let v = cell_number(value)?;
        SumTriple::from_dec(leaf, v, v.abs())
    }

    /// The hash.
    pub fn h(&self) -> [u8; 32] {
        self.h
    }

    /// The canonical text of `S` (3.1's form, no length limit).
    pub fn s(&self) -> String {
        self.s.to_text()
    }

    /// The canonical text of `A`.
    pub fn a(&self) -> String {
        self.a.to_text()
    }

    /// `A >= |S|`, compared exactly.
    pub(super) fn consistent(&self) -> bool {
        self.a.cmp_signed(&self.s.abs()) != Ordering::Less
    }
}

fn num(d: &Dec) -> RootResult<Vec<u8>> {
    d.encode().map_err(sum_err)
}

/// 6.2: the sum node over two triples. `A >= |S|` must hold for each child, exactly, else
/// `E_ROOT_SUM`, even when the hash would be consistent. The sums are exact: past the type's
/// width, or with an exponent past `i16le`, is `E_ROOT_SUM`.
pub fn sum_node(l: &SumTriple, r: &SumTriple) -> RootResult<SumTriple> {
    if !l.consistent() || !r.consistent() {
        return fail(Code::RootSum, "A is below |S|");
    }
    let mut b = vec![0x02];
    for t in [l, r] {
        b.extend(t.h);
        b.extend(num(&t.s)?);
        b.extend(num(&t.a)?);
    }
    let wide = || RootError::new(Code::RootSum, "", "a sum wider than the type");
    let s = l.s.add(&r.s).ok_or_else(wide)?;
    let a = l.a.add(&r.a).ok_or_else(wide)?;
    SumTriple::from_dec(sha256(&b), s, a)
}

/// 6.2 and RFC 9162: walks a sum tree's inclusion proof from `leaf` at `index` in a tree of
/// `size` leaves to the top triple. `E_ROOT_PATH` for the path, `E_ROOT_SUM` for a combine.
pub fn walk_sum(index: u64, size: u64, leaf: SumTriple, path: &[SumTriple]) -> RootResult<SumTriple> {
    walk(index, size, leaf, path, sum_node)
}
