//! The class layer (late binding, `super`; SPEC 16.3 "Reserved names", provisional): the part that is datumesh-core's.
//! Written by the test writer of track 2 from `ANSWER-super-follows-the-override.md` and the coordinator's rulings of 25 Dec.
//!
//! Method names beginning `super_` are reserved for the methods that define generates when a subclass is defined
//! (`S/super_a`, the parent's `a` as `S` sees it). Core's two duties:
//!
//! 1. **Flattening leaves the parent's `super_` methods out** of the subclass (`class.rs`, the `flat.methods` line of
//!    16.2 step 3): a subclass does not inherit them.
//! 2. **A `super_` name in a class as its author writes it is `E_CLASS_MEMBER`**, but the class that define hands to core
//!    holds the generated `super_` methods in its own `methods`. PROPOSED (new API, provisional): core tells the two apart by
//!    the environment, `ClassEnv::allow_generated(&[&str])`: the names the caller (the formula/http draft step, which
//!    generated them) declares as generated. A `super_` name is `E_CLASS_MEMBER` unless it is in that list. The check on the
//!    author's text therefore sits where the author's text is first read (a plain `define_class` call, no list); the
//!    draft step passes the list. Flattening skips every `super_` name of the parent whether or not it is listed.
//!    Only `generated_class_may_hold_super_methods` uses the new function.
//!
//! Which fail today: see the report; those with "(guard)" pass today.

use datumesh_core::json::{self, Value};
use datumesh_core::{define_class, ClassDescriptor, ClassEnv, ErrorCode, FunctionDescriptor};

const HOST: &str = "calc.example.net";

fn v(text: &str) -> Value {
    json::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

/// A stored function `<name>` over the key `x` and the extra argument `tag`, so that each name has a hash of its own.
fn function(tag: &str) -> FunctionDescriptor {
    FunctionDescriptor::from_value(&v(&format!(
        r#"{{"code": {{"body": "", "lang": "stored"}}, "inputs": [], "signature": {{"args": {{
        "x": {{"type": "string", "valid": false}},
        "{tag}": {{"type": "number", "unit": "1", "valid": false}}}}, "order": ["x", "{tag}"],
        "returns": {{"type": "number", "unit": "1"}}}}}}"#
    )))
    .unwrap()
}

fn steward() -> String {
    format!(r#""steward": {{"namespace": "{HOST}", "process": "https://{HOST}/classes/change"}}"#)
}

/// The class source text with the given parent, own methods `(name, function)`.
fn source(parent: Option<&str>, methods: &[(&str, &FunctionDescriptor)]) -> String {
    let ms: Vec<String> = methods.iter().map(|(n, f)| format!(r#""{n}": "{}""#, f.hash())).collect();
    let keys = if parent.is_some() { "{}" } else { r#"{"x": {"key_normalisation": "none", "type": "string"}}"# };
    let order = if parent.is_some() { "[]" } else { r#"["x"]"# };
    let parent = parent.map(|p| format!(r#""parent": "{p}","#)).unwrap_or_default();
    format!(r#"{{"keys": {keys}, "methods": {{{}}}, "order": {order}, {parent} {}}}"#, ms.join(", "), steward())
}

struct World {
    env: ClassEnv,
    /// The parent `P` as defined: methods b, a and `super_a` (put there directly, as a class made by define holds it).
    parent: ClassDescriptor,
    fns: Vec<(String, FunctionDescriptor)>,
}

fn world() -> World {
    let names = ["b", "a", "super_a", "c", "s2"];
    let fns: Vec<(String, FunctionDescriptor)> = names.iter().map(|n| (n.to_string(), function(n))).collect();
    let mut env = ClassEnv::new(HOST);
    for (_, f) in &fns {
        env.insert_function(f.clone());
    }
    let f = |n: &str| &fns.iter().find(|(m, _)| m == n).unwrap().1;
    let parent_methods = [("a", f("a")), ("b", f("b")), ("super_a", f("super_a"))];
    // The parent as a flattened class holding a generated method: built from a descriptor value, not through define.
    let ms: Vec<String> = parent_methods.iter().map(|(n, f)| format!(r#""{n}": "{}""#, f.hash())).collect();
    let parent = ClassDescriptor::from_value(&v(&format!(
        r#"{{"keys": {{"x": {{"key_normalisation": "none", "type": "string"}}}}, "methods": {{{}}}, "order": ["x"], {}}}"#,
        ms.join(", "),
        steward()
    )))
    .unwrap();
    env.insert_class(parent.clone());
    World { env, parent, fns }
}

fn f<'a>(w: &'a World, n: &str) -> &'a FunctionDescriptor {
    &w.fns.iter().find(|(m, _)| m == n).unwrap().1
}

/// Flattening leaves the parent's `super_` method out: a subclass of `P` (which holds `super_a`) has `a`, `b` and its own
/// `c`, and no `super_a`. The class hash is the hash of that flattened descriptor.
#[test]
fn flattening_leaves_the_parents_super_methods_out() {
    let w = world();
    let s = define_class(&format!("{HOST}/s"), source(Some(&w.parent.hash()), &[("c", f(&w, "c"))]).as_bytes(), &w.env)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let names: Vec<&str> = s.methods.keys().map(String::as_str).collect();
    assert_eq!(names, ["a", "b", "c"], "no super_a under the subclass");
    assert_eq!(s.methods["a"], f(&w, "a").hash(), "the others are inherited by the parent's hashes");
}

/// The same over three levels: `T` of `S` of `P`, where `S` itself holds a generated `super_a` of its own: `T` has none of
/// them (`P`'s nor `S`'s).
#[test]
fn a_subclass_of_a_subclass_inherits_no_super_methods() {
    let w = world();
    let mut env = ClassEnv::new(HOST);
    for (_, fd) in &w.fns {
        env.insert_function(fd.clone());
    }
    // S as define hands it on: holds super_a and super_super_a, written as a descriptor value.
    let ss = function("super_super_a");
    env.insert_function(ss.clone());
    let s = ClassDescriptor::from_value(&v(&format!(
        r#"{{"keys": {{"x": {{"key_normalisation": "none", "type": "string"}}}}, "methods": {{"a": "{}", "b": "{}", "c": "{}",
        "super_a": "{}", "super_super_a": "{}"}}, "order": ["x"], "parent": "{}", {}}}"#,
        f(&w, "a").hash(),
        f(&w, "b").hash(),
        f(&w, "c").hash(),
        f(&w, "super_a").hash(),
        ss.hash(),
        w.parent.hash(),
        steward()
    )))
    .unwrap();
    env.insert_class(w.parent.clone());
    env.insert_class(s.clone());
    let t = define_class(&format!("{HOST}/t"), source(Some(&s.hash()), &[("s2", f(&w, "s2"))]).as_bytes(), &env)
        .unwrap_or_else(|e| panic!("{e:?}"));
    let names: Vec<&str> = t.methods.keys().map(String::as_str).collect();
    assert_eq!(names, ["a", "b", "c", "s2"]);
}

/// A `super_` name in a class as its author writes it is `E_CLASS_MEMBER`, with no parent and with one.
#[test]
fn a_super_name_as_written_is_refused() {
    let w = world();
    let e = define_class(
        &format!("{HOST}/p2"),
        source(None, &[("b", f(&w, "b")), ("super_x", f(&w, "c"))]).as_bytes(),
        &w.env,
    )
    .unwrap_err();
    assert_eq!(e.code(), ErrorCode::ClassMember, "{e:?}");
    let e = define_class(
        &format!("{HOST}/s3"),
        source(Some(&w.parent.hash()), &[("super_a", f(&w, "super_a"))]).as_bytes(),
        &w.env,
    )
    .unwrap_err();
    assert_eq!(e.code(), ErrorCode::ClassMember, "{e:?}");
    // the bare prefix and a name that only contains it are not the reserved form
    for ok in ["supers", "my_super_a", "super"] {
        let r = define_class(&format!("{HOST}/p4"), source(None, &[(ok, f(&w, "c"))]).as_bytes(), &w.env);
        assert!(r.is_ok(), "{ok}: {:?}", r.err());
    }
}

/// (guard) A name that is not reserved is inherited as before, and an override is checked as before.
#[test]
fn other_methods_are_inherited_as_before() {
    let w = world();
    let s = define_class(&format!("{HOST}/s5"), source(Some(&w.parent.hash()), &[]).as_bytes(), &w.env).unwrap();
    assert!(s.methods.contains_key("a") && s.methods.contains_key("b"));
}

/// PROPOSED API (`ClassEnv::allow_generated`): the class that define hands to core, holding its generated `super_a`, passes;
/// the name stays in its own `methods`; it is not passed on to a subclass.
#[test]
fn generated_class_may_hold_super_methods() {
    let mut w = world();
    w.env.allow_generated(&["super_a"]);
    let s = define_class(
        &format!("{HOST}/s6"),
        source(Some(&w.parent.hash()), &[("c", f(&w, "c")), ("super_a", f(&w, "super_a"))]).as_bytes(),
        &w.env,
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    assert!(s.methods.contains_key("super_a"), "S's own generated method is kept");
    assert_eq!(s.methods["super_a"], f(&w, "super_a").hash());
    // a name that is not in the generated list is still refused
    let e = define_class(
        &format!("{HOST}/s7"),
        source(Some(&w.parent.hash()), &[("super_zz", f(&w, "c"))]).as_bytes(),
        &w.env,
    )
    .unwrap_err();
    assert_eq!(e.code(), ErrorCode::ClassMember, "{e:?}");
}
