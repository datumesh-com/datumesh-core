//! The classes round (CONTRACT-classes-round.md), core's API additions. These tests name items this crate does not
//! have yet, so this file does not compile until they exist (no stubs were written): run the other test files
//! with `--test <name>` meanwhile. Proposed names (the implementer may adjust them, with the test, only by asking
//! first; everything below is additive on `#[non_exhaustive]` types, so core is 0.3.12, a minor):
//!
//! * K8: `KeyNormalisation::LabelFold` (`label_fold`, appended to `ALL`) and the free function
//!   `fold_label(&str) -> String`: Unicode default (full) case folding, then NFC, each run of White_Space one
//!   U+0020, leading and trailing spaces removed. It is total (no `Result`): the caller checks the folded text.
//!   `LabelFold.check(text)` is 3.5 first (`E_CANON_STRING`), then `E_KEY_NORMALISATION` unless `text` equals its
//!   own folding; the empty string is refused as under every rule but `none` (the vectors do not test it).
//! * K10: `ResolutionKind::Chain` (`chain`, appended to `ALL`) and `Resolution::chain(from, to, asof)`.
//! * K13: `ArgExtras::default_literal: Option<String>`, the lexical value of a literal `"default"`.
//! * K9, C2, C7: `Described::extensions: Vec<DescribeExtension>` (`function`, `fn_hash`, `publisher`),
//!   `Described::facets: Option<BTreeMap<String, Vec<String>>>`, `DescribeKind::Catalog`,
//!   `FunctionAnswer::with_facets(BTreeMap<String, Vec<String>>)`.
//! * C2: `check_find_result(&[u8]) -> Result<FindResult>` for the vector kind `find-result` (a search result: a
//!   JSON object whose members are the mesh's; checked are `publisher` (the host of `fn`, D108), `source` (a DNS
//!   name) and `facets`), `FindResult { publisher, source, facets }`.
//!
//! The vectors of kind `find-result` live in the directory describe/ (valid) and invalid/.

mod common;

use std::collections::BTreeMap;

use common::*;
use datumesh_core::json::Value;
use datumesh_core::{
    check_describe, check_find_result, fold_label, DescribeKind, ErrorCode, FunctionAnswer, FunctionDescriptor,
    KeyNormalisation, Resolution, ResolutionKind,
};

/// The new `find-result` vectors (16).
const FIND_RESULT: [&str; 16] = [
    "describe/find-result-facets",
    "describe/find-result-facets-absent",
    "describe/find-result-facets-eight",
    "describe/find-result-facets-none-value",
    "describe/find-result-facets-several",
    "describe/find-result-facets-thirty-two",
    "invalid/describe-find-result-facets-duplicate",
    "invalid/describe-find-result-facets-empty",
    "invalid/describe-find-result-facets-empty-list",
    "invalid/describe-find-result-facets-nine",
    "invalid/describe-find-result-facets-not-a-list",
    "invalid/describe-find-result-facets-not-a-name",
    "invalid/describe-find-result-facets-not-a-string",
    "invalid/describe-find-result-facets-too-long",
    "invalid/describe-find-result-facets-unknown-key",
    "invalid/describe-find-result-facets-unsorted",
];

fn facets(pairs: &[(&str, &[&str])]) -> BTreeMap<String, Vec<String>> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.iter().map(|s| s.to_string()).collect())).collect()
}

// ---- K8: label_fold and fold_label ----

#[test]
fn label_fold_is_a_rule_of_the_closed_list() {
    assert_eq!(KeyNormalisation::from_name("label_fold"), Some(KeyNormalisation::LabelFold));
    assert_eq!(KeyNormalisation::LabelFold.as_str(), "label_fold");
    assert_eq!(KeyNormalisation::LabelFold.to_string(), "label_fold");
    assert_eq!(KeyNormalisation::ALL.last(), Some(&KeyNormalisation::LabelFold));
    assert_eq!(KeyNormalisation::ALL.len(), 7);
    for not_a_rule in ["Label_Fold", "label-fold", "label_fold ", "fold"] {
        assert_eq!(KeyNormalisation::from_name(not_a_rule), None, "{not_a_rule:?}");
    }
}

#[test]
fn fold_label_ignores_case_and_extra_spaces() {
    for (input, want) in [
        ("apple", "apple"),
        ("Apple", "apple"),
        ("APPLE", "apple"),
        ("  Apple   ", "apple"),
        ("Green   APPLE ", "green apple"),
        ("green apple", "green apple"),
        ("\tgreen\t\tapple\n", "green apple"),
        ("a\u{00A0}b", "a b"),
        ("a\u{3000}\u{2003} b", "a b"),
        ("a\u{2028}b", "a b"),
        ("a\u{0085}b", "a b"),
        ("   ", ""),
        ("", ""),
        ("1 USD", "1 usd"),
        // full case folding, not lowercasing
        ("Stra\u{00DF}e", "strasse"),
        ("STRASSE", "strasse"),
        ("\u{0130}", "i\u{0307}"), // I with dot above folds to i + combining dot
        ("\u{FB01}", "fi"),        // the ligature
        ("\u{03A3}\u{0391}\u{03A3}", "\u{03C3}\u{03B1}\u{03C3}"), // capital sigmas; no final-sigma rule
        ("\u{03C2}", "\u{03C3}"),  // final sigma folds to sigma
        ("\u{017F}", "s"),         // long s
        ("\u{01C5}", "\u{01C6}"),  // titlecase dz with caron
        // NFC after folding
        ("E\u{0301}COLE", "\u{00E9}cole"),
        ("e\u{0301}cole", "\u{00E9}cole"),
        ("\u{00C9}cole", "\u{00E9}cole"),
        ("\u{212B}", "\u{00E5}"), // angstrom sign
        // non-Latin
        ("\u{0416}\u{0423}\u{041A}", "\u{0436}\u{0443}\u{043A}"),
        ("\u{65E5}\u{672C}\u{8A9E}", "\u{65E5}\u{672C}\u{8A9E}"),
    ] {
        assert_eq!(fold_label(input), want, "{input:?}");
    }
}

#[test]
fn a_folded_label_is_canonical_and_folding_is_idempotent() {
    for input in [
        "Apple",
        "  Green   APPLE ",
        "Stra\u{00DF}e",
        "\u{0130}stanbul",
        "e\u{0301}cole",
        "\u{03A3}\u{0391}\u{03A3}",
        "A\u{00A0}\u{00A0}B",
        "\u{FB01}x",
        "X  y\tz",
    ] {
        let folded = fold_label(input);
        assert_eq!(fold_label(&folded), folded, "idempotent: {input:?}");
        KeyNormalisation::LabelFold.check(&folded).unwrap_or_else(|e| panic!("{input:?} -> {folded:?}: {e}"));
    }
}

#[test]
fn label_fold_check_accepts_only_its_own_folding() {
    let ok = |s: &str| KeyNormalisation::LabelFold.check(s);
    for good in ["apple", "green apple", "strasse", "1 usd", "\u{00E9}cole", "i\u{0307}", "x"] {
        ok(good).unwrap_or_else(|e| panic!("{good:?}: {e}"));
    }
    for bad in [
        "Apple",
        "APPLE",
        "Green apple",
        "stra\u{00DF}e",
        " apple",
        "apple ",
        "a  b",
        "a\u{00A0}b",
        "a\u{3000}b",
        "\u{FB01}",
        "\u{03C2}",
    ] {
        assert_eq!(ok(bad).unwrap_err().code(), ErrorCode::KeyNormalisation, "{bad:?}");
    }
    // 3.5 first: a tab, a control, NFD, are not strings under any rule
    for bad in ["a\tb", "a\nb", "e\u{0301}", "a\u{0}b"] {
        assert_eq!(ok(bad).unwrap_err().code(), ErrorCode::CanonString, "{bad:?}");
    }
    assert_eq!(ok(&"a".repeat(1025)).unwrap_err().code(), ErrorCode::CanonLimit);
    ok(&"a".repeat(1024)).unwrap();
    // never repaired by check; the empty string is refused as under every rule but none
    assert_eq!(ok("").unwrap_err().code(), ErrorCode::KeyNormalisation);
    assert_eq!(ok("   ").unwrap_err().code(), ErrorCode::KeyNormalisation);
    // the other rules are as they were: keys stay strict, a request label alone is repaired
    assert_eq!(KeyNormalisation::UpperAscii.check("apple").unwrap_err().code(), ErrorCode::KeyNormalisation);
    assert_eq!(KeyNormalisation::NfcStrict.check("a  b").unwrap_err().code(), ErrorCode::KeyNormalisation);
    KeyNormalisation::NoRule.check("Apple").unwrap();
}

#[test]
fn label_fold_is_written_on_a_string_argument_like_the_other_rules() {
    let v = vector_by_id("function/lookup-label-fold");
    let d = FunctionDescriptor::from_json(str_of(&v, "input").as_bytes()).unwrap();
    assert_eq!(d.arg_extras["label"].key_normalisation, Some(KeyNormalisation::LabelFold));
    assert_eq!(String::from_utf8(d.canonical()).unwrap(), str_of(&v, "canonical"));
    // it is the same descriptor with upper_ascii in its place but for the rule: another hash
    let upper = str_of(&v, "input").replace("label_fold", "upper_ascii");
    assert_ne!(FunctionDescriptor::from_json(upper.as_bytes()).unwrap().hash(), d.hash());
}

// ---- K10: the chain resolution ----

#[test]
fn chain_is_a_resolution_kind_with_an_asof() {
    assert_eq!(ResolutionKind::from_name("chain"), Some(ResolutionKind::Chain));
    assert_eq!(ResolutionKind::Chain.as_str(), "chain");
    assert_eq!(ResolutionKind::from_name("Chain"), None);
    assert_eq!(ResolutionKind::ALL.last(), Some(&ResolutionKind::Chain));
    let r =
        Resolution::chain("successor", "shop.example.org/product(sku:\"A2\")", "2026-06-01T00:00:00.000000Z").unwrap();
    assert_eq!(r.kind, ResolutionKind::Chain);
    assert_eq!(r.from, "successor");
    assert_eq!(r.to, "shop.example.org/product(sku:\"A2\")");
    assert_eq!(r.asof.as_deref(), Some("2026-06-01T00:00:00.000000Z"));
    // as a lookup: no asof, no chain resolution; the asof is an instant
    assert!(
        Resolution::new("successor", ResolutionKind::Chain, "k").is_err(),
        "a chain needs its asof: Resolution::chain"
    );
    assert!(Resolution::chain("successor", "k", "2026-06-01").is_err());
    // the other kinds carry no asof, as before
    assert_eq!(Resolution::new("a", ResolutionKind::Alias, "b").unwrap().asof, None);
}

// ---- K13: the literal in the descriptor's extras ----

#[test]
fn a_literal_default_is_in_the_arguments_extras() {
    let v = vector_by_id("function/default-literal-number");
    let d = FunctionDescriptor::from_json(str_of(&v, "input").as_bytes()).unwrap();
    let e = &d.arg_extras["rank"];
    assert_eq!(e.default_literal.as_deref(), Some("1"));
    assert!(!e.default_asof, "a literal is not the asof default");
    let v = vector_by_id("function/default-literal-boolean");
    let d = FunctionDescriptor::from_json(str_of(&v, "input").as_bytes()).unwrap();
    assert_eq!(d.arg_extras["flag"].default_literal.as_deref(), Some("true"));
    // the asof default has no literal
    let asof = FunctionDescriptor::from_json(
        br#"{"code":{"body":"","lang":"stored"},"inputs":[],"signature":{"args":{"d":{"type":"date","valid":true,"default":"asof"}},"order":["d"],"returns":"string"}}"#,
    )
    .unwrap();
    assert!(asof.arg_extras["d"].default_asof);
    assert_eq!(asof.arg_extras["d"].default_literal, None);
}

// ---- K9, C2, C7: what check_describe reports ----

fn described(id: &str) -> datumesh_core::Described {
    let v = vector_by_id(id);
    let functions: Vec<FunctionDescriptor> = match v.get("functions") {
        Some(Value::Array(a)) => a.iter().map(|f| FunctionDescriptor::from_value(f).unwrap()).collect(),
        _ => Vec::new(),
    };
    let mut held = BTreeMap::new();
    for (name, d) in v.get("classes").and_then(Value::as_object).unwrap_or(&[]) {
        held.insert(name.clone(), datumesh_core::ClassDescriptor::from_value(d).unwrap());
    }
    datumesh_core::check_describe_with(str_of(&v, "input").as_bytes(), &held, &functions)
        .unwrap_or_else(|e| panic!("{id}: {e}"))
}

#[test]
fn describe_reports_facets_of_function_and_class_answers() {
    let want = facets(&[
        ("domain", &["finance"]),
        ("frequency", &["daily"]),
        ("measure", &["exchange_rate"]),
        ("region", &["ea"]),
        ("thing", &["currency"]),
    ]);
    for id in ["describe/function-facets", "describe/class-facets"] {
        let d = described(id);
        assert_eq!(d.facets.as_ref(), Some(&want), "{id}");
    }
    assert_eq!(
        described("describe/function-facets-several").facets,
        Some(facets(&[("domain", &["finance", "tools"]), ("region", &["ea", "gb", "us", "world"])]))
    );
    assert_eq!(
        described("describe/function-facets-none-value").facets,
        Some(facets(&[("region", &["none"]), ("thing", &["none"])]))
    );
    for id in ["describe/function-facets-absent", "describe/class-facets-absent"] {
        assert_eq!(described(id).facets, None, "{id}");
    }
    // an object answer has none
    assert_eq!(described("describe/object-label-absent").facets, None);
}

#[test]
fn describe_reports_the_extensions_of_an_object_answer() {
    let d = described("describe/object-extensions");
    assert_eq!(d.kind, DescribeKind::Object);
    let got: Vec<(&str, &str)> = d.extensions.iter().map(|e| (e.function.as_str(), e.publisher.as_str())).collect();
    assert_eq!(
        got,
        [
            ("calc.example.net/fx_extra/carry", "calc.example.net"),
            ("calc.example.net/fx_extra/spread", "calc.example.net")
        ]
    );
    assert_eq!(d.extensions[0].fn_hash, "7399c8806ecec1293663d9c319c1b5eff93bbea9d552442eb1ffb07731bf5b28");
    assert_eq!(d.extensions[1].fn_hash, "17c1c71ab6905873101f98712686b7c8f025ebe34722c84149f29b05456630fe");
    assert!(described("describe/object-extensions-absent").extensions.is_empty());
    assert!(described("describe/function-facets").extensions.is_empty());
    assert!(described("describe/class-facets").extensions.is_empty());
    // two hosts: ascending by fn, each its own publisher
    let d = described("describe/object-extensions-two-hosts");
    let fns: Vec<&str> = d.extensions.iter().map(|e| e.function.as_str()).collect();
    let mut sorted = fns.clone();
    sorted.sort_unstable();
    assert_eq!(fns, sorted);
    assert!(d.extensions.iter().map(|e| e.publisher.as_str()).collect::<std::collections::BTreeSet<_>>().len() == 2);
}

#[test]
fn describe_of_the_catalogue_root_needs_no_class() {
    let d = described("describe/catalog");
    assert_eq!(d.kind, DescribeKind::Catalog);
    assert_eq!(d.class, "");
    assert_eq!(d.function, None);
    assert_eq!(described("describe/catalog-no-domains").kind, DescribeKind::Catalog);
    assert_eq!(described("describe/catalog-one-top").kind, DescribeKind::Catalog);
    // the answer is the mesh's, unsigned; kinds before this release stay what they were
    assert_eq!(described("describe/object-label").kind, DescribeKind::Object);
    let v = vector_by_id("describe/catalog");
    let a = parse(str_of(&v, "input"));
    // an extra member of the root, or a missing one, is E_DESCRIBE
    assert_eq!(
        check_describe(&edit(&a, &["extra"], Some(text("x"))).to_jcs(), &BTreeMap::new()).unwrap_err().code(),
        ErrorCode::Describe
    );
    assert_eq!(
        check_describe(&edit(&a, &["rule"], None).to_jcs(), &BTreeMap::new()).unwrap_err().code(),
        ErrorCode::Describe
    );
    assert_eq!(
        check_describe(&edit(&a, &["host"], None).to_jcs(), &BTreeMap::new()).unwrap_err().code(),
        ErrorCode::Describe
    );
    // the rule is https://<host>/catalog/rule
    let bad = edit(&a, &["rule"], Some(text("https://mesh.example.org/catalog/rules")));
    assert_eq!(check_describe(&bad.to_jcs(), &BTreeMap::new()).unwrap_err().code(), ErrorCode::Describe);
}

#[test]
fn a_function_answer_is_built_with_facets() {
    let v = vector_by_id("describe/function-facets-absent");
    let functions: Vec<FunctionDescriptor> = match v.get("functions") {
        Some(Value::Array(a)) => a.iter().map(|f| FunctionDescriptor::from_value(f).unwrap()).collect(),
        _ => panic!("the vector holds its function"),
    };
    let answer = parse(str_of(&v, "input"));
    let name = str_of(&answer, "fn");
    let f = functions.iter().find(|f| f.hash() == str_of(&answer, "fn_hash")).expect("the function by hash");
    let base = FunctionAnswer::new(name, f).unwrap();
    let want = facets(&[("domain", &["finance"]), ("measure", &["exchange_rate", "yield"]), ("region", &["ea"])]);
    let with = base.clone().with_facets(want.clone()).unwrap();
    let value = with.to_value();
    assert_eq!(
        value.get("facets").unwrap().to_jcs(),
        br#"{"domain":["finance"],"measure":["exchange_rate","yield"],"region":["ea"]}"#.to_vec()
    );
    // its body checks, and the checker reads the facets back
    let d = check_describe(&with.to_json(), &BTreeMap::new()).unwrap();
    assert_eq!(d.facets, Some(want));
    // without facets nothing is written
    assert!(base.to_value().get("facets").is_none());
    // the bounds, as the answer's check has them
    for bad in [
        facets(&[]),
        facets(&[("measure", &[])]),
        facets(&[("measure", &["b", "a"])]),
        facets(&[("measure", &["a", "a"])]),
        facets(&[("measure", &["Upper"])]),
        facets(&[("measure", &["a", "b", "c", "d", "e", "f", "g", "h", "i"])]),
        facets(&[("thing", &["xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"])]),
        facets(&[("colour", &["blue"])]),
    ] {
        assert_eq!(base.clone().with_facets(bad.clone()).unwrap_err().code(), ErrorCode::Describe, "{bad:?}");
    }
    base.clone().with_facets(facets(&[("thing", &["xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"])])).unwrap();
}

// ---- C2: find results ----

#[test]
fn the_new_find_result_vectors() {
    let mut problems = Vec::new();
    let all: Vec<Value> = {
        let mut v = vectors("describe");
        v.extend(vectors("invalid"));
        v.into_iter().filter(|v| FIND_RESULT.contains(&str_of(v, "id"))).collect()
    };
    assert_eq!(all.len(), FIND_RESULT.len(), "the new find-result vectors are all there (spec at bee3be6)");
    for v in &all {
        let id = str_of(v, "id");
        assert_eq!(str_of(v, "kind"), "find-result", "{id}");
        match (is_valid(v), check_find_result(str_of(v, "input").as_bytes())) {
            (true, Ok(_)) => {}
            (true, Err(e)) => problems.push(format!("{id}: expected success, got {e}")),
            (false, Err(e)) if e.code_str() == str_of(v, "error") => {}
            (false, other) => problems.push(format!("{id}: expected {}, got {:?}", str_of(v, "error"), other.err())),
        }
    }
    assert!(problems.is_empty(), "{} find-result vectors fail:\n{}", problems.len(), problems.join("\n"));
}

#[test]
fn a_find_result_reports_publisher_source_and_facets() {
    let r = check_find_result(
        br#"{"fn":"rates.example.org/relay/ecb.europa.eu/fx_reference","publisher":"rates.example.org","source":"ecb.europa.eu","facets":{"region":["ea"]},"score":3,"anything":{"the":"mesh's"}}"#,
    )
    .unwrap();
    assert_eq!(r.publisher.as_deref(), Some("rates.example.org"));
    assert_eq!(r.source.as_deref(), Some("ecb.europa.eu"));
    assert_eq!(r.facets, Some(facets(&[("region", &["ea"])])));
    // the rest is the mesh's; nothing is required
    let r = check_find_result(br#"{}"#).unwrap();
    assert_eq!((r.publisher, r.source, r.facets), (None, None, None));
    // a domain inside the name is never the publisher (D108)
    let bad = br#"{"fn":"rates.example.org/relay/ecb.europa.eu/fx_reference","publisher":"ecb.europa.eu"}"#;
    assert_eq!(check_find_result(bad).unwrap_err().code(), ErrorCode::Describe);
    assert_eq!(
        check_find_result(br#"{"publisher":"rates.example.org"}"#).unwrap_err().code(),
        ErrorCode::Describe,
        "publisher without fn"
    );
    assert_eq!(check_find_result(br#"{"source":"not a domain"}"#).unwrap_err().code(), ErrorCode::Describe);
    assert_eq!(check_find_result(br#"{"source":1}"#).unwrap_err().code(), ErrorCode::Describe);
    // not an object; not JSON (6.1's codes)
    assert_eq!(check_find_result(br#"[]"#).unwrap_err().code(), ErrorCode::Describe);
    assert_eq!(check_find_result(br#""x""#).unwrap_err().code(), ErrorCode::Describe);
    assert_ne!(check_find_result(b"{").unwrap_err().code(), ErrorCode::Describe);
}
