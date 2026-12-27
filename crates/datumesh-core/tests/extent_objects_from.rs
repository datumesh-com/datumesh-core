//! The class member `extent.objects_from` (DESIGN-object-lists-and-slices.md section 3, test block A; SPEC 16.1 and 16.2
//! step 7, provisional, the class layer), written before the code.
//!
//! `"extent": {"objects_from": ["net"]}`: a non-empty array of method names of the flattened class, ascending and unique, each a
//! STORED method taking EXACTLY the class keys, in class order. Not inherited (like the rest of `extent`). `objects_from` and
//! `extent.keys` together are refused; `exists` may stand beside `objects_from`.
//!
//! Codes (the design's table): `objects_from` not an array of strings, or empty: `E_SCHEMA`; a name that is no method name:
//! `E_CANON_NAME`; not ascending or twice: `E_CANON_SET`; `objects_from` beside `keys`, a name not in `methods`, the lookup
//! method, a method that is not stored, a method whose arguments are not exactly the class keys: `E_CLASS_MEMBER`.
//!
//! Where the design is open, the stricter reading: (1) a name in `objects_from` that is the lookup method is refused even if the
//! lookup were stored; (2) a subclass that adds keys and names a parent's method (which takes only the parent's keys) is
//! `E_CLASS_MEMBER`; (3) a subclass that names an inherited method that takes all its keys is accepted; (4) an empty
//! `extent` object stays `E_SCHEMA`. No accessor of `ClassDescriptor` is assumed: the member is read in the canonical bytes.
//! Existing hashes: every `class` vector still defines to its `flattened` text and `class_hash`.

mod common;

use datumesh_core::json::{self, Value};
use datumesh_core::{define_class, sha256_hex, ClassDescriptor, ClassEnv, ErrorCode, FunctionDescriptor};

const HOST: &str = "calc.example.net";
const P: &str = "calc.example.net/p";
const S: &str = "calc.example.net/s";

fn v(text: &str) -> Value {
    json::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

fn function(lang: &str, tag: &str, args: &[&str], order: &[&str]) -> FunctionDescriptor {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let order: Vec<String> = order.iter().map(|o| format!("\"{o}\"")).collect();
    let body = if lang == "stored" { String::new() } else { "1\n".to_string() };
    FunctionDescriptor::from_value(&v(&format!(
        r#"{{"code": {{"body": {}, "lang": "{lang}"}}, "inputs": [], "signature": {{"args": {{{}}}, "order": [{}],
        "returns": {{"type": "number", "unit": "1"}}}}}}"#,
        String::from_utf8(Value::String(body).to_jcs()).unwrap(),
        args.join(", "),
        order.join(", ")
    )))
    .unwrap_or_else(|e| panic!("{tag}: {e:?}"))
}

const KX: &str = r#""x": {"type": "string", "valid": false}"#;
const KN: &str = r#""n": {"type": "number", "unit": "1", "valid": false}"#;
const KY: &str = r#""y": {"type": "string", "valid": false}"#;

/// Methods are told apart by their `order` (and so their hash): stored `net`, `ex`, `more`, `two_keys` (x, y), a formula `comp`.
fn world() -> (ClassEnv, Vec<(&'static str, FunctionDescriptor)>) {
    let fns = vec![
        ("net", function("stored", "net", &[KX], &["x"])),
        ("ex", function("stored", "ex", &[KX, KN], &["x", "n"])),
        ("comp", function("formula", "comp", &[KX], &["x"])),
        ("more", function("stored", "more", &[KX, KN], &["n", "x"])),
        ("net2", function("stored", "net2", &[KX, KY], &["x", "y"])),
        ("named", {
            let c = format!(r#"{{"type": "string", "classes": ["{P}"]}}"#);
            FunctionDescriptor::from_value(&v(&format!(
                r#"{{"code": {{"body": "", "lang": "stored"}}, "inputs": [], "signature": {{"args": {{"label": {{"type": "string", "valid": false}}}},
                "order": ["label"], "returns": {c}}}}}"#
            )))
            .unwrap()
        }),
    ];
    let mut env = ClassEnv::new(HOST);
    for (_, f) in &fns {
        env.insert_function(f.clone());
    }
    (env, fns)
}

fn h(fns: &[(&'static str, FunctionDescriptor)], m: &str) -> String {
    fns.iter().find(|(n, _)| *n == m).unwrap().1.hash()
}

fn steward() -> String {
    format!(r#""steward": {{"namespace": "{HOST}", "process": "https://{HOST}/classes/change"}}"#)
}

/// The author's text of `P` with these methods (names) and the `extent` member text (or none).
fn text(fns: &[(&'static str, FunctionDescriptor)], methods: &[&str], extent: Option<&str>) -> String {
    let ms: Vec<String> = methods.iter().map(|m| format!(r#""{m}": "{}""#, h(fns, m))).collect();
    let ext = extent.map(|e| format!(r#""extent": {e},"#)).unwrap_or_default();
    format!(
        r#"{{"keys": {{"x": {{"key_normalisation": "none", "type": "string"}}}}, {ext} "methods": {{{}}}, "order": ["x"], {}}}"#,
        ms.join(", "),
        steward()
    )
}

fn define_p(env: &ClassEnv, src: &str) -> datumesh_core::Result<ClassDescriptor> {
    define_class(P, src.as_bytes(), env)
}

fn code_of(env: &ClassEnv, src: &str) -> ErrorCode {
    match define_p(env, src) {
        Ok(c) => panic!("accepted: {src} as {}", String::from_utf8(c.canonical()).unwrap()),
        Err(e) => e.code(),
    }
}

fn canonical(c: &ClassDescriptor) -> String {
    String::from_utf8(c.canonical()).unwrap()
}

const BASE: &[&str] = &["comp", "ex", "net"];

// ---- 1. accepted, and in the class hash; a class without it keeps its hash ---------------------------------------------

#[test]
fn from_is_accepted_and_is_in_the_class_hash() {
    let (env, fns) = world();
    let with =
        define_p(&env, &text(&fns, BASE, Some(r#"{"objects_from": ["net"]}"#))).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(canonical(&with).contains(r#""extent":{"objects_from":["net"]}"#), "{}", canonical(&with));
    assert_eq!(with.hash(), sha256_hex(&with.canonical()));
    let without = define_p(&env, &text(&fns, BASE, None)).unwrap();
    assert_ne!(with.hash(), without.hash(), "objects_from is part of the hash");
    assert!(!canonical(&without).contains("extent"), "a class without it has no member");
    // another list, another hash; read back as it was
    let back = ClassDescriptor::from_json(&with.canonical()).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(back, with);
}

/// `exists` may stand beside `objects_from`, unchanged (a boolean function of exactly the class keys).
#[test]
fn exists_may_stand_beside_from() {
    let (mut env, fns) = world();
    let exists = FunctionDescriptor::from_value(&v(&format!(
        r#"{{"code": {{"body": "", "lang": "stored"}}, "inputs": [], "signature": {{"args": {{{KX}}}, "order": ["x"], "returns": "boolean"}}}}"#
    )))
    .unwrap();
    env.insert_function(exists.clone());
    let ext = format!(r#"{{"exists": "{}", "objects_from": ["net"]}}"#, exists.hash());
    let c = define_p(&env, &text(&fns, BASE, Some(&ext))).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(canonical(&c).contains(r#""objects_from":["net"]"#));
    assert!(canonical(&c).contains(&exists.hash()));
}

#[test]
fn several_methods_in_from() {
    let (env, fns) = world();
    let mut methods: Vec<&str> = BASE.to_vec();
    methods.push("net2");
    // net2 takes (x, y): not the class keys; the class here has the one key x, so only `net` and a second one-key stored
    // method qualify. A second stored method of exactly (x):
    let _ = methods;
    let (mut env2, fns2) = (env, fns);
    let doc = FunctionDescriptor::from_value(&v(&format!(
        r#"{{"code": {{"body": "", "lang": "stored"}}, "inputs": [], "signature": {{"args": {{{KX}}}, "order": ["x"],
        "returns": "date"}}}}"#
    )))
    .unwrap();
    env2.insert_function(doc.clone());
    let src = format!(
        r#"{{"keys": {{"x": {{"key_normalisation": "none", "type": "string"}}}}, "extent": {{"objects_from": ["doc", "net"]}},
        "methods": {{"doc": "{}", "net": "{}"}}, "order": ["x"], {}}}"#,
        doc.hash(),
        h(&fns2, "net"),
        steward()
    );
    let c = define_p(&env2, &src).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(canonical(&c).contains(r#""objects_from":["doc","net"]"#), "{}", canonical(&c));
}

// ---- 2. each fault of the table ---------------------------------------------------------------------------------------

#[test]
fn each_fault_has_its_code() {
    let (env, fns) = world();
    let t = |ext: &str| text(&fns, BASE, Some(ext));
    // E_SCHEMA: not an array, not strings, empty, an empty extent
    for ext in [
        r#"{"objects_from": "net"}"#,
        r#"{"objects_from": [1]}"#,
        r#"{"objects_from": []}"#,
        r#"{}"#,
        r#"{"objects_from": null}"#,
    ] {
        assert_eq!(code_of(&env, &t(ext)), ErrorCode::Schema, "{ext}");
    }
    // E_CANON_NAME: a string that is no method name
    for ext in [r#"{"objects_from": ["Net"]}"#, r#"{"objects_from": ["a b"]}"#, r#"{"objects_from": [""]}"#] {
        assert_eq!(code_of(&env, &t(ext)), ErrorCode::CanonName, "{ext}");
    }
    // E_CANON_SET: not ascending, twice
    for ext in [r#"{"objects_from": ["net", "ex"]}"#, r#"{"objects_from": ["net", "net"]}"#] {
        assert_eq!(code_of(&env, &t(ext)), ErrorCode::CanonSet, "{ext}");
    }
    // E_CLASS_MEMBER: a name not in methods; the lookup method; not stored; arguments other than exactly the class keys
    let member = |ext: &str, methods: &[&str], extra: &str| {
        let src = text(&fns, methods, Some(ext));
        let src = if extra.is_empty() { src } else { src.replacen(r#""keys""#, &format!(r#"{extra} "keys""#), 1) };
        code_of(&env, &src)
    };
    assert_eq!(member(r#"{"objects_from": ["zz"]}"#, BASE, ""), ErrorCode::ClassMember, "not a method");
    assert_eq!(
        member(r#"{"objects_from": ["comp"]}"#, BASE, ""),
        ErrorCode::ClassMember,
        "a formula method is not stored"
    );
    assert_eq!(member(r#"{"objects_from": ["ex"]}"#, BASE, ""), ErrorCode::ClassMember, "a further argument (x, n)");
    let with_lookup: Vec<&str> = BASE.iter().copied().chain(["named"]).collect();
    assert_eq!(
        member(r#"{"objects_from": ["named"]}"#, &with_lookup, r#""lookup": "named","#),
        ErrorCode::ClassMember,
        "the lookup method"
    );
}

/// `objects_from` beside `keys`: one list, one source.
#[test]
fn from_beside_keys_is_refused() {
    let (mut env, fns) = world();
    let keys_fn = FunctionDescriptor::from_value(&v(&format!(
        r#"{{"code": {{"body": "", "lang": "stored"}}, "inputs": [], "signature": {{"args": {{{KX}}}, "order": ["x"], "returns": "boolean"}}}}"#
    )))
    .unwrap();
    env.insert_function(keys_fn.clone());
    let ext = format!(r#"{{"keys": "{}", "objects_from": ["net"]}}"#, keys_fn.hash());
    assert_eq!(code_of(&env, &text(&fns, BASE, Some(&ext))), ErrorCode::ClassMember);
}

// ---- 3. subclasses ----------------------------------------------------------------------------------------------------

fn sub_text(parent: &ClassDescriptor, keys: &str, order: &str, methods: &str, extent: Option<&str>) -> String {
    let ext = extent.map(|e| format!(r#""extent": {e},"#)).unwrap_or_default();
    format!(
        r#"{{"keys": {keys}, {ext} "methods": {{{methods}}}, "order": {order}, "parent": "{}", {}}}"#,
        parent.hash(),
        steward()
    )
}

#[test]
fn a_subclass_does_not_inherit_from_and_names_it_again() {
    let (mut env, fns) = world();
    let p = define_p(&env, &text(&fns, BASE, Some(r#"{"objects_from": ["net"]}"#))).unwrap();
    env.insert_class(p.clone());
    // without objects_from: none (extent is the class's own, 16.2 step 3)
    let s = define_class(S, sub_text(&p, "{}", "[]", "", None).as_bytes(), &env).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(!canonical(&s).contains("extent"), "{}", canonical(&s));
    // naming an inherited method that takes all its keys: accepted (the objects are those of the defining class's cells)
    let s = define_class(S, sub_text(&p, "{}", "[]", "", Some(r#"{"objects_from": ["net"]}"#)).as_bytes(), &env)
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(canonical(&s).contains(r#""objects_from":["net"]"#));
}

/// A subclass that adds a key and names a parent's method (which takes only the parent's keys): `E_CLASS_MEMBER`.
#[test]
fn a_subclass_that_adds_a_key_cannot_name_a_parents_method() {
    let (mut env, fns) = world();
    let p = define_p(&env, &text(&fns, BASE, Some(r#"{"objects_from": ["net"]}"#))).unwrap();
    env.insert_class(p.clone());
    let keys = r#"{"y": {"key_normalisation": "none", "type": "string"}}"#;
    let src = sub_text(&p, keys, r#"["y"]"#, "", Some(r#"{"objects_from": ["net"]}"#));
    let e = define_class(S, src.as_bytes(), &env).expect_err("refused");
    assert_eq!(e.code(), ErrorCode::ClassMember, "{e:?}");
    // naming a method of its own that takes both keys (stored, x then y) is accepted
    let src = sub_text(
        &p,
        keys,
        r#"["y"]"#,
        &format!(r#""net2": "{}""#, h(&fns, "net2")),
        Some(r#"{"objects_from": ["net2"]}"#),
    );
    define_class(S, src.as_bytes(), &env).unwrap_or_else(|e| panic!("{e:?}"));
}

// ---- existing hashes ----------------------------------------------------------------------------------------------------

fn env_of(vector: &Value) -> ClassEnv {
    let env = vector.get("env").unwrap();
    let mut out = ClassEnv::new(env.get("definer").and_then(Value::as_str).unwrap());
    if let Some(Value::Array(ms)) = env.get("generated") {
        out.allow_generated(&ms.iter().filter_map(Value::as_str).collect::<Vec<_>>());
    }
    if let Some(Value::Array(a)) = env.get("functions") {
        for f in a {
            out.insert_function(FunctionDescriptor::from_value(f).unwrap());
        }
    }
    if let Some(Value::Array(a)) = env.get("classes") {
        for c in a {
            out.insert_class(ClassDescriptor::from_value(c).unwrap());
        }
    }
    out
}

/// Every valid `class` vector of the spec still defines to its `class_hash` (no existing hash changes).
#[test]
fn the_class_vectors_keep_their_hashes() {
    let mut n = 0;
    for vec in common::vectors("class") {
        if vec.get("valid") != Some(&Value::Bool(true)) {
            continue;
        }
        let name = vec.get("name").and_then(Value::as_str).unwrap();
        let input = vec.get("input").and_then(Value::as_str).unwrap();
        let got = define_class(name, input.as_bytes(), &env_of(&vec)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(got.hash(), vec.get("class_hash").and_then(Value::as_str).unwrap(), "{name}");
        n += 1;
    }
    assert!(n >= 10, "the valid class vectors ran: {n}");
}

/// A yes/no stored method of exactly the class keys is accepted in `objects_from` (every cell that has a value counts, false
/// included: a rule of the readers, not of define).
#[test]
fn a_boolean_stored_method_is_accepted_in_from() {
    let (mut env, fns) = world();
    let flag = FunctionDescriptor::from_value(&v(&format!(
        r#"{{"code": {{"body": "", "lang": "stored"}}, "inputs": [], "signature": {{"args": {{{KX}}}, "order": ["x"], "returns": "boolean"}}}}"#
    )))
    .unwrap();
    env.insert_function(flag.clone());
    let src = format!(
        r#"{{"keys": {{"x": {{"key_normalisation": "none", "type": "string"}}}}, "extent": {{"objects_from": ["flag"]}},
        "methods": {{"flag": "{}"}}, "order": ["x"], {}}}"#,
        flag.hash(),
        steward()
    );
    let _ = fns;
    define_p(&env, &src).unwrap_or_else(|e| panic!("{e:?}"));
}
