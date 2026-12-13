//! Feature `roots`: the limits of exact sums and of 3.1's number encoding, past what the
//! vectors reach (`CONTRACT-roots-verifier.md` sections 2.3 and 5): S = 10^128, sums wider than
//! 34 digits (68 and 254), and `A >= |S|` compared exactly.
//!
//! Errata E9 (planner's ruling 2026-12-13-02): a sum is at most 300 characters as canonical
//! text, sign and point included. A computed sum past it is `E_ROOT_SUM`; so is `num(x)` of a
//! longer text. The exponent then stays within +-300, so the `i16le` rule of 3.1 follows from it,
//! and a text past `i16le` is refused by its length. Both sides of 300 are pinned here.
//!
//! The expected bytes and hashes were computed by an independent encoder written from 3.1's
//! table and checked against the 16 `value/number/*` vectors and `node/sum`. Written before the
//! module exists.
#![cfg(feature = "roots")]

#[path = "roots/support.rs"]
mod support;

use datumesh_core::json::Value;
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

/// 3.1 for sums: form 2 whenever the exponent passes `i8` or |c| reaches 2^127, up to 300
/// characters (E9), and nothing past them. E9 replaced the `i16le` bounds this test pinned
/// before (10^32767 was `020101ff7f`): such a text has 32768 characters and is now refused.
#[test]
fn number_encoding_to_300_characters() {
    let ten = |k: usize| format!("1{}", "0".repeat(k));
    let tenth = |k: usize| format!("0.{}1", "0".repeat(k - 1));
    assert_eq!(enc(&ten(128)), "0201018000", "S = 10^128: exponent 128, form 2");
    assert_eq!((ten(299).len(), tenth(298).len()), (300, 300));
    assert_eq!(enc(&ten(299)), "0201012b01", "10^299, 300 characters: exponent 299");
    assert_eq!(enc(&tenth(298)), "020101d6fe", "10^-298, 300 characters: exponent -298");
    assert_eq!(code(roots::encode_number_exact(&ten(300))), "E_ROOT_SUM", "10^300 has 301 characters (E9)");
    assert_eq!(code(roots::encode_number_exact(&tenth(299))), "E_ROOT_SUM", "10^-299 has 301 characters (E9)");
    assert_eq!(code(roots::encode_number_exact(&ten(32767))), "E_ROOT_SUM", "past 300 characters, within i16le");
    assert_eq!(code(roots::encode_number_exact(&ten(32768))), "E_ROOT_SUM", "exponent 32768 is past i16le");
    assert_eq!(code(roots::encode_number_exact(&tenth(32769))), "E_ROOT_SUM", "exponent -32769 is past i16le");
    // A cell is held to SPEC's 128 characters; a sum is not.
    assert_eq!(code(roots::encode_value("number", &string(&ten(128)))), "E_CANON_LIMIT");
    assert_eq!(enc(&ten(127)), to_hex(&roots::encode_value("number", &string(&ten(127))).unwrap()));
}

/// The widest sums E9 allows: 300 characters, either sign (n = 125). The sign counts: 300
/// nines is 300 characters, and their negative, 301, is refused (E9); 299 nines is the widest
/// negative integer.
#[test]
fn a_sum_of_300_characters() {
    let nines = "9".repeat(300);
    assert_eq!(
        enc(&nines),
        "027dffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0fddf45209455de142b4ae2e34b3a36fa3cd3f6e7a28b4f777c14bd0c8d267e0f8a8ae673bc9adb356c86c0b9d9d9500c1485b3d8abe4af436d9524de8db71c5211cf90981454a6ad8aad77c4ce1089ca59b7500883ce4170000"
    );
    assert_eq!(code(roots::encode_number_exact(&format!("-{nines}"))), "E_ROOT_SUM", "301 characters (E9)");
    assert_eq!(
        enc(&format!("-{}", "9".repeat(299))),
        "027d01000000000000000000000000000000000000000000000000000000000000000000000000181d8144b212dd4ff9ed54fbad07d6743c38938ec0c83a67da9f2bebeb6ac21ce7bba175e06b3b21c4b80eb2d609f17fb978102df2ec5eb4ad5011c568d0a7d22f7dcd4ba692f88e1da21d8dab1cff09090ac1cc58609cfd0000"
    );
    let x = t(H1, &nines, &nines);
    assert_eq!((x.s(), x.a()), (nines.clone(), nines.clone()));
}

/// E9: a combine whose sum reaches exactly 300 characters is exact; one whose sum would pass
/// 300 is `E_ROOT_SUM`, even when both children are within 300 (vectors
/// `tree/sum/300-characters` and `tree/sum/bad-combine-past-300` of the next draft). The sign
/// and the point count.
#[test]
fn a_combine_to_300_characters_and_past() {
    let n299 = "9".repeat(299);
    let ten299 = format!("1{}", "0".repeat(299));
    let x = node(&t(H1, &n299, &n299), &t(H2, "1", "1"));
    assert_eq!(to_hex(&x.h()), "242e8d29c9698663e1ec1d6829c946ed4b5a092e6b2b789bf7bacaf39f5106c0");
    assert_eq!((x.s(), x.a()), (ten299.clone(), ten299.clone()), "10^299: 300 characters");
    let n300 = "9".repeat(300);
    let past = roots::sum_node(&t(H1, &n300, &n300), &t(H2, "1", "1"));
    assert_eq!(code(past), "E_ROOT_SUM", "10^300: 301 characters");
    let neg = roots::sum_node(&t(H1, &format!("-{n299}"), &n299), &t(H2, "-1", "1"));
    assert_eq!(code(neg), "E_ROOT_SUM", "S = -10^299: 301 characters, though A = 10^299 has 300");
    let tiny = format!("0.{}1", "0".repeat(297));
    assert_eq!(tiny.len(), 300);
    let one = node(&t(H1, &tiny, &tiny), &t(H2, "1", "1"));
    assert_eq!(one.s().len(), 300, "1 + 10^-298: 300 characters");
    let frac = roots::sum_node(&t(H1, &tiny, &tiny), &t(H2, "10", "10"));
    assert_eq!(code(frac), "E_ROOT_SUM", "10 + 10^-298: 301 characters");
}

/// E9: a triple stated past 300 characters, or as `-0` (E16), is not a sum. `SumTriple::new`
/// stands alone, with no structure to name, so only the refusal is pinned here; the codes of a
/// stated value in a path, a top leaf's fields or an entry are pinned in `roots_errata.rs`.
#[test]
fn a_stated_triple_past_300_characters_or_minus_zero() {
    let ten300 = format!("1{}", "0".repeat(300));
    assert!(SumTriple::new(H1, &ten300, &ten300).is_err(), "301 characters");
    assert!(SumTriple::new(H1, "-0", "0").is_err(), "S = -0");
    assert!(SumTriple::new(H1, "0", "-0").is_err(), "A = -0");
    assert!(SumTriple::new(H1, "0", "0").is_ok());
}

/// A sum whose exponent does not fit `i16le` is `E_ROOT_SUM`, whether the type refuses it when
/// the triple is made or the combine refuses to encode it. Under E9 its length refuses it first.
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

/// Errata E19 (draft 4.2, 4.3): every count, a range's width included, is below 2^64. The vector
/// `result/bad-range-too-wide` has the width 2^64; the widest range below it has 2^64 - 1
/// points (0 to 2^64 - 2 by 1) and is accepted, with its width.
#[test]
fn e19_a_range_of_two_to_the_64_minus_1_points_is_accepted() {
    let group = |hi: &str| {
        object(vec![
            ("keys", Value::Array(vec![string("i")])),
            ("regular", object(vec![("lo", string("0")), ("hi", string(hi)), ("step", string("1"))])),
            ("type", string("integer")),
        ])
    };
    assert_eq!(roots::check_group(&group("18446744073709551614")).unwrap(), u64::MAX);
    assert_eq!(code(roots::check_group(&group("18446744073709551615"))), "E_ROOT_MANIFEST");
}
