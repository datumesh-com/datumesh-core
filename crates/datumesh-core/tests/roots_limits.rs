//! Feature `roots`: the limits of exact sums and of 3.1's number encoding, past what the
//! vectors reach (`CONTRACT-roots-verifier.md` sections 2.3 and 5). The module keeps sums in a
//! fixed-width type written for it (no new dependency), so these pin its floor: S = 10^128, sums
//! wider than 34 digits (68 and 254), the exponent past `i16le`, and `A >= |S|` compared exactly.
//!
//! The expected bytes and hashes were computed by an independent encoder written from 3.1's
//! table and checked against the 16 `value/number/*` vectors and `node/sum`. Written before the
//! module exists.
#![cfg(feature = "roots")]

#[path = "roots/support.rs"]
mod support;

use datumesh_core::roots::{self, RootResult, SumTriple};
use support::*;

const H1: [u8; 32] = [0x11; 32];
const H2: [u8; 32] = [0x22; 32];
const H3: [u8; 32] = [0x33; 32];

fn code<T: core::fmt::Debug>(r: RootResult<T>) -> String {
    match r {
        Ok(v) => format!("not refused: {v:?}"),
        Err(e) => e.code_str().to_string(),
    }
}

fn enc(t: &str) -> String {
    to_hex(&roots::encode_number_exact(t).unwrap_or_else(|e| panic!("{e}")))
}

fn t(h: [u8; 32], s: &str, a: &str) -> SumTriple {
    SumTriple::new(h, s, a).unwrap_or_else(|e| panic!("{e}"))
}

fn node(l: &SumTriple, r: &SumTriple) -> SumTriple {
    roots::sum_node(l, r).unwrap_or_else(|e| panic!("{e}"))
}

/// 3.1 for sums: form 2 whenever the exponent passes `i8` or |c| reaches 2^127, any exponent in
/// `i16le`, and nothing past it.
#[test]
fn number_encoding_to_the_i16_exponent() {
    let ten = |k: usize| format!("1{}", "0".repeat(k));
    let tenth = |k: usize| format!("0.{}1", "0".repeat(k - 1));
    assert_eq!(enc(&ten(128)), "0201018000", "S = 10^128: exponent 128, form 2");
    assert_eq!(enc(&ten(32767)), "020101ff7f", "the largest exponent of i16le");
    assert_eq!(enc(&tenth(32768)), "0201010080", "the smallest exponent of i16le");
    assert_eq!(code(roots::encode_number_exact(&ten(32768))), "E_ROOT_SUM", "exponent 32768 is past i16le");
    assert_eq!(code(roots::encode_number_exact(&tenth(32769))), "E_ROOT_SUM", "exponent -32769 is past i16le");
    // A cell is held to SPEC's 128 characters; a sum is not.
    assert_eq!(code(roots::encode_value("number", &string(&ten(128)))), "E_CANON_LIMIT");
    assert_eq!(enc(&ten(127)), to_hex(&roots::encode_value("number", &string(&ten(127))).unwrap()));
}

/// The floor of the fixed-width type: a coefficient of 300 digits, either sign (n = 125).
#[test]
fn a_300_digit_coefficient() {
    let nines = "9".repeat(300);
    assert_eq!(
        enc(&nines),
        "027dffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0fddf45209455de142b4ae2e34b3a36fa3cd3f6e7a28b4f777c14bd0c8d267e0f8a8ae673bc9adb356c86c0b9d9d9500c1485b3d8abe4af436d9524de8db71c5211cf90981454a6ad8aad77c4ce1089ca59b7500883ce4170000"
    );
    assert_eq!(
        enc(&format!("-{nines}")),
        "027d01000000000000000000000000000000000000000000000000000000000000000000000000f0220badf6baa21ebd4b51d1cb4c5c905c32c09185d74b08883eb42f372d981f07575198c436524ca93793f462626aff3eb7a4c27541b50bc926adb217248e3adee306f67ebab59527552883b31ef7635a648aff77c31be80000"
    );
    let x = t(H1, &nines, &nines);
    assert_eq!((x.s(), x.a()), (nines.clone(), nines.clone()));
}

/// A sum whose exponent does not fit `i16le` is `E_ROOT_SUM`, whether the type refuses it when
/// the triple is made or the combine refuses to encode it.
#[test]
fn a_sum_past_the_i16_exponent() {
    let zero = t(H2, "0", "0");
    for big in [format!("1{}", "0".repeat(32768)), format!("0.{}1", "0".repeat(32768))] {
        let r = SumTriple::new(H1, &big, &big).and_then(|x| roots::sum_node(&x, &zero));
        assert_eq!(code(r), "E_ROOT_SUM", "{} characters", big.len());
    }
}

/// 34 digits and more: an exact sum of a 34-digit integer and 10^-34 has 68 digits, and taking
/// the integer away again leaves 10^-34 exactly. A 34-digit context would lose it.
#[test]
fn sums_wider_than_34_digits() {
    let a = "1234567890123456789012345678901234";
    let b = "0.0000000000000000000000000000000001";
    let n3 = node(&t(H1, a, a), &t(H2, b, b));
    let ab = format!("{a}.0000000000000000000000000000000001");
    assert_eq!(to_hex(&n3.h()), "6ad214b34ff03ed064eaff7327f8cd2a817cefa029e80a36344c7e47eb3b2881");
    assert_eq!((n3.s(), n3.a()), (ab.clone(), ab));
    let n4 = node(&n3, &t(H3, &format!("-{a}"), a));
    assert_eq!(to_hex(&n4.h()), "a9eb7f15b6bdc2788f7ac6273cb7419d6575344bb1da7ae720a3dfe0e78c6841");
    assert_eq!(n4.s(), b);
    assert_eq!(n4.a(), "2469135780246913578024691357802468.0000000000000000000000000000000001");
}

/// The widest cells SPEC allows: 128 nines plus 10^-126 (each 128 characters) is exact over 254
/// digits; less 127 nines it is 9 x 10^127 + 10^-126.
#[test]
fn sums_of_the_widest_cells() {
    let big = "9".repeat(128);
    let tiny = format!("0.{}1", "0".repeat(125));
    let nbig = format!("-{}", "9".repeat(127));
    let frac = format!(".{}1", "0".repeat(125));
    for v in [&big, &tiny, &nbig] {
        assert_eq!(v.len(), 128);
        roots::encode_value("number", &string(v)).expect("a cell within SPEC's limit");
    }
    let n1 = node(&t(H1, &big, &big), &t(H2, &tiny, &tiny));
    assert_eq!(to_hex(&n1.h()), "de878454903d795c4c63120076255aa8ca62145bf2c6689f1c51d597e46bc9f1");
    assert_eq!((n1.s(), n1.a()), (format!("{big}{frac}"), format!("{big}{frac}")));
    let n2 = node(&n1, &t(H3, &nbig, &nbig[1..]));
    assert_eq!(to_hex(&n2.h()), "a7f1852938ee3dd632a80749d92c0a54103be3a597c3d8fffdc920655ec95d5e");
    assert_eq!(n2.s(), format!("9{}{frac}", "0".repeat(127)));
    assert_eq!(n2.a(), format!("10{}8{frac}", "9".repeat(126)));
}

/// 6.2: `A >= |S|` is compared exactly, at every combine, for each child.
#[test]
fn a_below_s_by_one_unit_in_the_68th_digit() {
    let s = "1234567890123456789012345678901234.0000000000000000000000000000000002";
    let a = "1234567890123456789012345678901234.0000000000000000000000000000000001";
    let ok = t(H2, "1", "1");
    assert_eq!(code(roots::sum_node(&t(H1, s, a), &ok)), "E_ROOT_SUM", "left child");
    assert_eq!(code(roots::sum_node(&ok, &t(H1, &format!("-{s}"), a))), "E_ROOT_SUM", "right child, S negative");
    let x = node(&t(H1, &format!("-{a}"), a), &ok);
    assert_eq!(x.s(), "-1234567890123456789012345678901233.0000000000000000000000000000000001");
}

/// 6.1: a path that is too long, too short, or for an index not below the size, is `E_ROOT_PATH`.
#[test]
fn paths_of_the_wrong_length() {
    let leaves: Vec<[u8; 32]> = (0u8..5).map(|k| h(&[k])).collect();
    let root = mth(&leaves);
    assert_eq!(roots::mth(&leaves).unwrap(), root);
    assert_eq!(roots::mth(&leaves[..1]).unwrap(), leaves[0], "MTH({{d0}}) = d0");
    for i in 0..5 {
        let p = proof(&leaves, i);
        assert_eq!(roots::walk_plain(i as u64, 5, leaves[i], &p).unwrap(), root, "proof {i}");
        let mut long = p.clone();
        long.push(root);
        assert_eq!(code(roots::walk_plain(i as u64, 5, leaves[i], &long)), "E_ROOT_PATH", "too long {i}");
        assert_eq!(code(roots::walk_plain(i as u64, 5, leaves[i], &p[..p.len() - 1])), "E_ROOT_PATH", "too short {i}");
    }
    assert_eq!(code(roots::walk_plain(5, 5, leaves[0], &proof(&leaves, 0))), "E_ROOT_PATH", "index = size");
    assert_eq!(code(roots::walk_plain(0, 0, leaves[0], &[])), "E_ROOT_PATH", "size 0");
    assert_eq!(code(roots::walk_plain(0, 1, leaves[0], &[leaves[1]])), "E_ROOT_PATH", "one leaf, one sibling");
    assert_eq!(code(roots::mth(&[])), "E_ROOT_MANIFEST");
    let leaf = t(H1, "1", "1");
    assert_eq!(code(roots::walk_sum(0, 1, leaf.clone(), &[leaf])), "E_ROOT_PATH", "sum tree, too long");
}
