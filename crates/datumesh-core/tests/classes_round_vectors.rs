//! The classes round (CONTRACT-classes-round.md), core's vectors: every new vector of the kinds core runs, through
//! the public API as it is today. Spec vectors at `spec` = datumesh-spec-cr bee3be6 (branch classes-round).
//!
//! Core's parts: K8 (the `label_fold` rule, the `resolved` member of an object answer, the lookup method's label),
//! K9 (`extensions` of an object answer), K10 (the `chain` resolution of an envelope), K13 (a literal `default` of
//! an argument), C2 (`facets` of a function answer and a class answer), C7 (the describe kind `catalog`). K5
//! changes nothing core checks (see `flattening_is_unchanged_by_k5`). The kinds `call` (41) and `formula` (18 new, 2
//! rewritten) are the formula library's and stay skipped; `find-result` (16) is run by `classes_round_api.rs`,
//! with the API tests that need names this crate does not have yet.
//!
//! Every test that runs a vector here fails today for the missing behaviour only; the unit tests at the end say
//! which of them pass today (they pin what must not change).

mod common;

use std::collections::BTreeMap;

use common::*;
use datumesh_core::json::Value;
use datumesh_core::{
    check_answer, check_describe, check_describe_with, define_class, sha256_hex, ClassDescriptor, ClassEnv, ErrorCode,
    FunctionDescriptor, KeyNormalisation, Request, Scalar, Type,
};

/// The new `class` vectors (1).
const CLASS: [&str; 1] = ["class/lookup-label-fold"];

/// The new `describe` vectors (78).
const DESCRIBE: [&str; 78] = [
    "describe/catalog",
    "describe/catalog-no-domains",
    "describe/catalog-one-top",
    "describe/catalog-tie-by-name",
    "describe/class-facets",
    "describe/class-facets-absent",
    "describe/class-facets-eight",
    "describe/class-facets-none-value",
    "describe/class-facets-several",
    "describe/class-facets-thirty-two",
    "describe/function-facets",
    "describe/function-facets-absent",
    "describe/function-facets-eight",
    "describe/function-facets-none-value",
    "describe/function-facets-several",
    "describe/function-facets-thirty-two",
    "describe/object-extensions",
    "describe/object-extensions-absent",
    "describe/object-extensions-one",
    "describe/object-extensions-two-hosts",
    "describe/object-label",
    "describe/object-label-absent",
    "invalid/describe-catalog-domain-member",
    "invalid/describe-catalog-domain-missing",
    "invalid/describe-catalog-domain-name",
    "invalid/describe-catalog-duplicate-domain",
    "invalid/describe-catalog-host",
    "invalid/describe-catalog-member",
    "invalid/describe-catalog-names-negative",
    "invalid/describe-catalog-no-host",
    "invalid/describe-catalog-no-rule",
    "invalid/describe-catalog-rule-host",
    "invalid/describe-catalog-rule-http",
    "invalid/describe-catalog-source-not-name",
    "invalid/describe-catalog-subject-not-key",
    "invalid/describe-catalog-subjects-order",
    "invalid/describe-catalog-subjects-string",
    "invalid/describe-catalog-tie-order",
    "invalid/describe-catalog-top-empty",
    "invalid/describe-catalog-top-member",
    "invalid/describe-catalog-top-no-label",
    "invalid/describe-catalog-top-six",
    "invalid/describe-class-extensions",
    "invalid/describe-class-facets-duplicate",
    "invalid/describe-class-facets-empty",
    "invalid/describe-class-facets-empty-list",
    "invalid/describe-class-facets-nine",
    "invalid/describe-class-facets-not-a-list",
    "invalid/describe-class-facets-not-a-name",
    "invalid/describe-class-facets-not-a-string",
    "invalid/describe-class-facets-too-long",
    "invalid/describe-class-facets-unknown-key",
    "invalid/describe-class-facets-unsorted",
    "invalid/describe-function-facets-duplicate",
    "invalid/describe-function-facets-empty",
    "invalid/describe-function-facets-empty-list",
    "invalid/describe-function-facets-nine",
    "invalid/describe-function-facets-not-a-list",
    "invalid/describe-function-facets-not-a-name",
    "invalid/describe-function-facets-not-a-string",
    "invalid/describe-function-facets-too-long",
    "invalid/describe-function-facets-unknown-key",
    "invalid/describe-function-facets-unsorted",
    "invalid/describe-method-facets",
    "invalid/describe-object-extensions-duplicate",
    "invalid/describe-object-extensions-empty",
    "invalid/describe-object-extensions-fn",
    "invalid/describe-object-extensions-hash",
    "invalid/describe-object-extensions-member",
    "invalid/describe-object-extensions-no-publisher",
    "invalid/describe-object-extensions-not-array",
    "invalid/describe-object-extensions-publisher",
    "invalid/describe-object-extensions-unsorted",
    "invalid/describe-object-facets",
    "invalid/describe-object-resolved-asof",
    "invalid/describe-object-resolved-call",
    "invalid/describe-object-resolved-key",
    "invalid/describe-object-resolved-kind",
];

/// The new `envelope` vectors (3).
const ENVELOPE: [&str; 3] =
    ["envelope/resolved-chain", "envelope/resolved-default-literal", "invalid/envelope-resolved-chain-asof"];

/// The new `function` vectors (13).
const FUNCTION: [&str; 13] = [
    "function/default-literal-boolean",
    "function/default-literal-hash-differs",
    "function/default-literal-number",
    "function/default-literal-number-unit",
    "function/default-literal-string",
    "function/lookup-label-fold",
    "invalid/function-default-boolean",
    "invalid/function-default-date",
    "invalid/function-default-empty",
    "invalid/function-default-not-a-string",
    "invalid/function-default-number-leading-zero",
    "invalid/function-default-number-trailing-zero",
    "invalid/function-default-number-word",
];

/// The new `normalisation` vectors (17).
const NORMALISATION: [&str; 17] = [
    "invalid/normalisation-label-fold-double-space",
    "invalid/normalisation-label-fold-ideographic-space",
    "invalid/normalisation-label-fold-leading-space",
    "invalid/normalisation-label-fold-mixed-non-ascii",
    "invalid/normalisation-label-fold-nbsp",
    "invalid/normalisation-label-fold-nfd",
    "invalid/normalisation-label-fold-only-spaces",
    "invalid/normalisation-label-fold-sharp-s",
    "invalid/normalisation-label-fold-tab",
    "invalid/normalisation-label-fold-trailing-space",
    "invalid/normalisation-label-fold-upper",
    "invalid/normalisation-label-fold-upper-first",
    "normalisation/label-fold-case-folded-sharp-s",
    "normalisation/label-fold-digits",
    "normalisation/label-fold-inner-space",
    "normalisation/label-fold-lower",
    "normalisation/label-fold-non-ascii",
];

fn array<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    match v.get(k) {
        Some(Value::Array(a)) => a,
        _ => &[],
    }
}

fn env_of(v: &Value) -> ClassEnv {
    let env = v.get("env").unwrap();
    let mut out = ClassEnv::new(str_of(env, "definer"));
    for f in array(env, "functions") {
        out.insert_function(FunctionDescriptor::from_value(f).unwrap_or_else(|e| panic!("{}: {e}", str_of(v, "id"))));
    }
    for c in array(env, "classes") {
        out.insert_class(ClassDescriptor::from_value(c).unwrap_or_else(|e| panic!("{}: {e}", str_of(v, "id"))));
    }
    out
}

fn held_of(v: &Value) -> BTreeMap<String, ClassDescriptor> {
    let mut held = BTreeMap::new();
    for (name, d) in v.get("classes").and_then(Value::as_object).unwrap_or(&[]) {
        held.insert(name.clone(), ClassDescriptor::from_value(d).unwrap());
    }
    held
}

/// The new vectors of `kind`, from their directory and `invalid/`, by id; every id of `ids` must be on disk.
fn new_vectors(kind: &str, ids: &[&str]) -> Vec<Value> {
    let all: Vec<Value> = vectors_of_kind(kind).into_iter().filter(|v| ids.contains(&str_of(v, "id"))).collect();
    assert_eq!(all.len(), ids.len(), "the new {kind} vectors are all there (spec at bee3be6)");
    all
}

fn assert_all(kind: &str, problems: Vec<String>) {
    assert!(problems.is_empty(), "{} new {kind} vectors fail:\n{}", problems.len(), problems.join("\n"));
}

fn expect_code(problems: &mut Vec<String>, id: &str, v: &Value, got: Result<(), datumesh_core::Error>) {
    match (is_valid(v), got) {
        (true, Ok(())) => {}
        (true, Err(e)) => problems.push(format!("{id}: expected success, got {e}")),
        (false, Err(e)) if e.code_str() == str_of(v, "error") => {}
        (false, other) => problems.push(format!("{id}: expected {}, got {:?}", str_of(v, "error"), other.err())),
    }
}

#[test]
fn the_new_vectors_are_all_there() {
    // 187 new files (CALL 41 and FORMULA 18 are skipped kinds; FIND_RESULT is in classes_round_api.rs) and 2 K5
    // rewrites of existing formula vectors.
    assert_eq!(CLASS.len() + DESCRIBE.len() + ENVELOPE.len() + FUNCTION.len() + NORMALISATION.len(), 112);
    for (kind, ids) in [
        ("function", &FUNCTION[..]),
        ("class", &CLASS[..]),
        ("normalisation", &NORMALISATION[..]),
        ("describe", &DESCRIBE[..]),
        ("envelope", &ENVELOPE[..]),
    ] {
        let v = new_vectors(kind, ids);
        assert_eq!(v.len(), ids.len());
        let valid = v.iter().filter(|x| is_valid(x)).count();
        let want_valid = match kind {
            "function" => 6,
            "class" => 1,
            "normalisation" => 5,
            "describe" => 22,
            _ => 2,
        };
        assert_eq!(valid, want_valid, "{kind}: valid ones");
    }
}

#[test]
fn the_new_function_vectors() {
    let mut problems = Vec::new();
    for v in new_vectors("function", &FUNCTION) {
        let id = str_of(&v, "id");
        match (is_valid(&v), FunctionDescriptor::from_json(str_of(&v, "input").as_bytes())) {
            (true, Ok(f)) => {
                if String::from_utf8_lossy(&f.canonical()) != str_of(&v, "canonical") {
                    problems.push(format!("{id}: canonical differs"));
                }
                if f.hash() != str_of(&v, "sha256") {
                    problems.push(format!("{id}: sha256 differs"));
                }
            }
            (true, Err(e)) => problems.push(format!("{id}: expected success, got {e}")),
            (false, Err(e)) if e.code_str() == str_of(&v, "error") => {}
            (false, other) => problems.push(format!("{id}: expected {}, got {:?}", str_of(&v, "error"), other.err())),
        }
    }
    assert_all("function", problems);
}

#[test]
fn the_new_class_vector() {
    let mut problems = Vec::new();
    for v in new_vectors("class", &CLASS) {
        let id = str_of(&v, "id");
        match define_class(str_of(&v, "name"), str_of(&v, "input").as_bytes(), &env_of(&v)) {
            Ok(flat) => {
                if String::from_utf8_lossy(&flat.canonical()) != str_of(&v, "flattened") {
                    problems.push(format!("{id}: flattened differs"));
                }
                if flat.hash() != str_of(&v, "class_hash") {
                    problems.push(format!("{id}: class_hash differs"));
                }
            }
            Err(e) => problems.push(format!("{id}: {e}")),
        }
    }
    assert_all("class", problems);
}

#[test]
fn the_new_normalisation_vectors() {
    let mut problems = Vec::new();
    for v in new_vectors("normalisation", &NORMALISATION) {
        let id = str_of(&v, "id");
        let Some(rule) = KeyNormalisation::from_name(str_of(&v, "rule")) else {
            problems.push(format!("{id}: no rule {}", str_of(&v, "rule")));
            continue;
        };
        expect_code(&mut problems, id, &v, rule.check(str_of(&v, "text")));
    }
    assert_all("normalisation", problems);
}

#[test]
fn the_new_describe_vectors() {
    let mut problems = Vec::new();
    for v in new_vectors("describe", &DESCRIBE) {
        let id = str_of(&v, "id");
        let functions: Vec<FunctionDescriptor> =
            array(&v, "functions").iter().map(|f| FunctionDescriptor::from_value(f).unwrap()).collect();
        let got = if functions.is_empty() {
            check_describe(str_of(&v, "input").as_bytes(), &held_of(&v))
        } else {
            check_describe_with(str_of(&v, "input").as_bytes(), &held_of(&v), &functions)
        };
        expect_code(&mut problems, id, &v, got.map(|_| ()));
    }
    assert_all("describe", problems);
}

#[test]
fn the_new_envelope_vectors() {
    let mut problems = Vec::new();
    for v in new_vectors("envelope", &ENVELOPE) {
        let id = str_of(&v, "id");
        let req = v.get("request").unwrap();
        let request = Request::new(str_of(req, "cell_id"), req.get("asof").and_then(Value::as_str)).unwrap();
        let status = v.get("status").and_then(Value::as_number_text).unwrap().parse().unwrap();
        let got = check_answer(status, str_of(&v, "input").as_bytes(), &keys(&v), &request);
        match (is_valid(&v), got) {
            (true, Ok(a)) => {
                if a.outcome.as_str() != str_of(&v, "outcome") {
                    problems.push(format!("{id}: outcome {}", a.outcome.as_str()));
                }
            }
            (true, Err(e)) => problems.push(format!("{id}: expected success, got {e}")),
            (false, Err(e)) if e.code_str() == str_of(&v, "error") => {}
            (false, other) => problems.push(format!("{id}: expected {}, got {:?}", str_of(&v, "error"), other.err())),
        }
    }
    assert_all("envelope", problems);
}

// ---- K13 unit tests: a literal default in a function descriptor (7), through the JSON API only ----

fn number_fn(default: Option<&str>) -> Value {
    let default = default.map(|d| format!(r#","default":{d}"#)).unwrap_or_default();
    parse(&format!(
        r#"{{"code":{{"body":"","lang":"stored"}},"inputs":[],"signature":{{"args":{{"rank":{{"type":"number","unit":"1","valid":false{default}}},"subject":{{"type":"string","valid":false}}}},"order":["subject","rank"],"returns":"string"}}}}"#
    ))
}

fn arg_fn(arg_type: &str, extra: &str, default: &str) -> Value {
    parse(&format!(
        r#"{{"code":{{"body":"","lang":"stored"}},"inputs":[],"signature":{{"args":{{"x":{{"type":"{arg_type}","valid":false{extra},"default":{default}}}}},"order":["x"],"returns":"string"}}}}"#
    ))
}

fn code_of(v: &Value) -> Option<ErrorCode> {
    FunctionDescriptor::from_value(v).err().map(|e| e.code())
}

#[test]
fn a_literal_default_is_part_of_the_descriptor_and_the_hash() {
    let with = FunctionDescriptor::from_value(&number_fn(Some(r#""1""#))).expect("default \"1\" on a number of unit 1");
    let without = FunctionDescriptor::from_value(&number_fn(None)).unwrap();
    assert_ne!(with.hash(), without.hash(), "the default is hashed");
    assert!(String::from_utf8(with.canonical()).unwrap().contains(r#""default":"1""#));
    // It reads back as it was.
    assert_eq!(FunctionDescriptor::from_json(&with.canonical()).unwrap(), with);
    // An existing descriptor keeps its hash: this one has no default.
    assert!(!String::from_utf8(without.canonical()).unwrap().contains("default"));
}

#[test]
fn a_literal_default_is_a_lexical_value_of_the_arguments_type() {
    // Valid: each type's lexical form (3).
    for (ty, extra, d) in [
        ("number", r#","unit":"1""#, r#""1""#),
        ("number", r#","unit":"USD""#, r#""-1.5""#),
        ("number", r#","unit":"1""#, r#""0""#),
        ("boolean", "", r#""true""#),
        ("boolean", "", r#""false""#),
        ("string", "", r#""main""#),
        ("date", "", r#""2026-03-16""#),
    ] {
        let v = arg_fn(ty, extra, d);
        if let Some(c) = code_of(&v) {
            panic!("{ty} default {d}: expected success, got {c:?}");
        }
    }
    // E_SCHEMA at define: not a lexical value of the type, or not a JSON string.
    for (ty, extra, d) in [
        ("number", r#","unit":"1""#, r#""1e3""#),
        ("number", r#","unit":"1""#, r#""+1""#),
        ("number", r#","unit":"1""#, r#"" 1""#),
        ("number", r#","unit":"1""#, "1"),
        ("number", r#","unit":"1""#, "null"),
        ("boolean", "", r#""True""#),
        ("boolean", "", "true"),
        ("date", "", r#""2026-02-30""#),
        ("date", "", r#""2026-03-16T00:00:00.000000Z""#),
        ("string", "", "1"),
        ("string", "", "null"),
        ("string", "", "[]"),
    ] {
        assert_eq!(code_of(&arg_fn(ty, extra, d)), Some(ErrorCode::Schema), "{ty} default {d}");
    }
}

#[test]
fn the_asof_default_is_unchanged() {
    // On a valid-time date or instant, "asof" is still the evaluation-asof default (16.7); on any other
    // argument it is still an error with today's code (E_CANON_TYPE: the asof default is for date and instant only).
    let date = parse(
        r#"{"code":{"body":"","lang":"stored"},"inputs":[],"signature":{"args":{"d":{"type":"date","valid":true,"default":"asof"}},"order":["d"],"returns":"string"}}"#,
    );
    let d = FunctionDescriptor::from_value(&date).unwrap();
    assert!(d.arg_extras["d"].default_asof);
    assert_eq!(code_of(&arg_fn("number", r#","unit":"1""#, r#""asof""#)), Some(ErrorCode::CanonType));
    assert_eq!(code_of(&arg_fn("string", "", r#""asof""#)), Some(ErrorCode::CanonType));
}

// ---- K8 unit tests that pass today and must keep passing ----

#[test]
fn a_lookup_method_with_a_label_fold_label_defines_and_the_lookup_value_may_be_empty() {
    // The lookup's return type is {"type": "string", "classes": [...]}, unchanged; a withdrawn label is a cell
    // whose value is "" (K8), a string value like any other (3.5). Core checks the signature only.
    let v = vector_by_id("class/lookup-label-fold");
    define_class(str_of(&v, "name"), str_of(&v, "input").as_bytes(), &env_of(&v)).expect("class/lookup-label-fold");
    let s = Scalar::from_lexical(Type::String, "").expect("the empty string is a string value");
    assert_eq!(s.canonical(), br#"{"type":"string","value":""}"#.to_vec());
    // A class that points `lookup` at a method returning a number is still refused.
    for id in ["invalid/class-lookup-returns", "invalid/class-lookup-signature"] {
        let v = vector_by_id(id);
        let e = define_class(str_of(&v, "name"), str_of(&v, "input").as_bytes(), &env_of(&v)).unwrap_err();
        assert_eq!(e.code_str(), str_of(&v, "error"), "{id}");
    }
}

#[test]
fn flattening_is_unchanged_by_k5() {
    // K5 (an inherited method reads the cells of the class that defines it) changes names and bindings, which
    // are the formula library's and the mesh's. Core's flattening still lists every inherited method, with the
    // function hash the definer's descriptor gave it: from the hashes alone, D (the nearest ancestor whose own
    // descriptor gave m that hash) is found by the caller.
    let v = vector_by_id("class/subclass-flattened");
    let flat = define_class(str_of(&v, "name"), str_of(&v, "input").as_bytes(), &env_of(&v)).unwrap();
    let flat = String::from_utf8(flat.canonical()).unwrap();
    assert_eq!(flat, str_of(&v, "flattened"));
    assert!(flat.contains(r#""rate":"530bf86365ff4afb5a70196542d45f293fad5909026e015eddcfd866290f85b8""#));
    assert!(flat.contains(r#""fixing_date":"da0afe5c735342a1d433b1174af6b96dfd77c79a7f5708b2f7a2265963456df4""#));
    assert_eq!(sha256_hex(flat.as_bytes()), str_of(&v, "class_hash"));
}

// ---- C2 and K9 focused cases, by editing a valid vector's answer ----

fn answer_of(id: &str) -> (Value, Value) {
    let v = vector_by_id(id);
    let a = parse(str_of(&v, "input"));
    (v, a)
}

fn describe_code(v: &Value, a: &Value) -> Option<ErrorCode> {
    let functions: Vec<FunctionDescriptor> =
        array(v, "functions").iter().map(|f| FunctionDescriptor::from_value(f).unwrap()).collect();
    check_describe_with(&a.to_jcs(), &held_of(v), &functions).err().map(|e| e.code())
}

#[test]
fn facets_belong_to_function_and_class_answers_only() {
    let (_, facets_fn) = answer_of("describe/function-facets");
    let facets = facets_fn.get("facets").cloned().expect("the function answer has facets");
    // a class answer
    let (v, class) = answer_of("describe/class-facets-absent");
    assert_eq!(describe_code(&v, &class), None);
    assert_eq!(describe_code(&v, &edit(&class, &["facets"], Some(facets.clone()))), None);
    // not an object answer, not a method entry, not a catalog root, not a find-result-less shape
    let (v, obj) = answer_of("describe/object-label-absent");
    assert_eq!(describe_code(&v, &edit(&obj, &["facets"], Some(facets.clone()))), Some(ErrorCode::Describe));
    // an empty list, an empty object and a ninth value are refused, a list of eight is not
    let (v, f) = answer_of("describe/function-facets-absent");
    for (bad, want) in [
        (r#"{"measure":["a1","a2","a3","a4","a5","a6","a7","a8"]}"#, None),
        (r#"{"measure":["a1","a2","a3","a4","a5","a6","a7","a8","a9"]}"#, Some(ErrorCode::Describe)),
        (r#"{"measure":[]}"#, Some(ErrorCode::Describe)),
        (r#"{}"#, Some(ErrorCode::Describe)),
        (r#"{"measure":["b","a"]}"#, Some(ErrorCode::Describe)),
        (r#"{"measure":["a","a"]}"#, Some(ErrorCode::Describe)),
        (r#"{"measure":["A"]}"#, Some(ErrorCode::Describe)),
        (r#"{"measure":["a b"]}"#, Some(ErrorCode::Describe)),
        (r#"{"measure":["1a"]}"#, Some(ErrorCode::Describe)),
        (r#"{"measure":["a_"]}"#, Some(ErrorCode::Describe)),
        (r#"{"measure":["a__b"]}"#, Some(ErrorCode::Describe)),
        (r#"{"Measure":["a"]}"#, Some(ErrorCode::Describe)),
        (r#"{"measure":["é"]}"#, Some(ErrorCode::Describe)),
        (r#"[]"#, Some(ErrorCode::Describe)),
        (r#""finance""#, Some(ErrorCode::Describe)),
        ("null", Some(ErrorCode::Describe)),
    ] {
        assert_eq!(describe_code(&v, &edit(&f, &["facets"], Some(parse(bad)))), want, "{bad}");
    }
}

#[test]
fn extensions_belong_to_object_answers_only() {
    let (v, obj) = answer_of("describe/object-extensions");
    let ext = obj.get("extensions").cloned().unwrap();
    assert_eq!(describe_code(&v, &obj), None);
    // a function answer and a class answer refuse them
    let (fv, f) = answer_of("describe/function-facets-absent");
    assert_eq!(describe_code(&fv, &edit(&f, &["extensions"], Some(ext.clone()))), Some(ErrorCode::Describe));
    let (cv, c) = answer_of("describe/class-facets-absent");
    assert_eq!(describe_code(&cv, &edit(&c, &["extensions"], Some(ext))), Some(ErrorCode::Describe));
    // an entry with a fourth member, an uppercase fn_hash, an empty list: refused
    let one = |entry: &str| edit(&obj, &["extensions"], Some(parse(&format!("[{entry}]"))));
    let h = "7399c8806ecec1293663d9c319c1b5eff93bbea9d552442eb1ffb07731bf5b28";
    let ok = format!(r#"{{"fn":"calc.example.net/fx_extra/carry","fn_hash":"{h}","publisher":"calc.example.net"}}"#);
    assert_eq!(describe_code(&v, &one(&ok)), None);
    let extra = ok.replace('}', r#","note":"x"}"#);
    assert_eq!(describe_code(&v, &one(&extra)), Some(ErrorCode::Describe));
    assert_eq!(describe_code(&v, &one(&ok.replace(h, &h.to_uppercase()))), Some(ErrorCode::Describe));
    // the publisher is the host of fn, as for a function answer (D108)
    assert_eq!(
        describe_code(&v, &one(&ok.replace(r#""publisher":"calc.example.net""#, r#""publisher":"example.net""#))),
        Some(ErrorCode::Describe)
    );
    assert_eq!(describe_code(&v, &edit(&obj, &["extensions"], Some(parse("[]")))), Some(ErrorCode::Describe));
    // an answer without `extensions` is as valid as before
    assert_eq!(describe_code(&v, &edit(&obj, &["extensions"], None)), None);
}

#[test]
fn an_object_answers_resolved_is_one_lookup_and_nothing_else() {
    let (v, obj) = answer_of("describe/object-label");
    assert_eq!(describe_code(&v, &obj), None);
    let resolved = obj.get("resolved").cloned().unwrap();
    // absent: as valid as before
    assert_eq!(describe_code(&v, &edit(&obj, &["resolved"], None)), None);
    // a class answer does not carry it
    let (cv, c) = answer_of("describe/class-facets-absent");
    assert_eq!(describe_code(&cv, &edit(&c, &["resolved"], Some(resolved.clone()))), Some(ErrorCode::Describe));
    // an alias or a chain resolution is not a lookup; two resolutions are not one; none is not one
    let res0 = |r: &Value| match r.get("resolutions") {
        Some(Value::Array(a)) => a[0].clone(),
        _ => panic!(),
    };
    let lookup = res0(&resolved);
    let wrap = |items: Vec<Value>| edit(&resolved, &["resolutions"], Some(Value::Array(items)));
    for items in [vec![], vec![lookup.clone(), lookup.clone()]] {
        assert_eq!(describe_code(&v, &edit(&obj, &["resolved"], Some(wrap(items)))), Some(ErrorCode::Describe));
    }
    for kind in ["alias", "chain", "default", "method"] {
        let r = edit(&lookup, &["kind"], Some(text(kind)));
        assert_eq!(
            describe_code(&v, &edit(&obj, &["resolved"], Some(wrap(vec![r])))),
            Some(ErrorCode::Describe),
            "{kind}"
        );
    }
    // the asof is an instant, and present
    let r = edit(&lookup, &["asof"], Some(text("2026-06-01")));
    assert_eq!(describe_code(&v, &edit(&obj, &["resolved"], Some(wrap(vec![r])))), Some(ErrorCode::Describe));
    let r = edit(&lookup, &["asof"], None);
    assert_eq!(describe_code(&v, &edit(&obj, &["resolved"], Some(wrap(vec![r])))), Some(ErrorCode::Describe));
    // resolved has exactly call and resolutions (no aliases_tx: nothing was resolved by alias)
    let r = edit(&resolved, &["aliases_tx"], Some(text("2026-06-01T00:00:00.000000Z")));
    assert_eq!(describe_code(&v, &edit(&obj, &["resolved"], Some(r))), Some(ErrorCode::Describe));
}
