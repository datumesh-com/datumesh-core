//! The class layer's vectors that are core's (datumesh-spec-over `vectors/class/layer-*.json`, 3 valid;
//! `vectors/invalid/class-layer-*.json`, 5 invalid; `vectors/invalid/function-layer-view-false.json`, 1), made by
//! `tools/gen_vectors_class_layer.py`. Descriptions begin "class-layer: ".
//!
//! WHAT THIS EXPECTS TO FIND: core reads vectors from its `spec` submodule (`common::vectors`, `spec/vectors/<group>`), which
//! only the coordinator can move. Until the submodule holds these 9 files, `the_layer_vectors_are_in_the_spec_submodule`
//! FAILS ON PURPOSE (it counts them), and the other two have nothing to run. Where it is moved, the three tests check:
//! every valid class vector defines to its `flattened` text and `class_hash`; every invalid one to its `error`; the function
//! vector (`"view": false`) is `E_SCHEMA`. The old `every_class_vector_defines_or_fails_with_its_code` count (52) will move by
//! the 8 class ones: that file is the coordinator's to update (an existing test, not changed here).

mod common;

use common::*;
use datumesh_core::json::Value;
use datumesh_core::{define_class, ClassDescriptor, ClassEnv, FunctionDescriptor};

fn is_layer(v: &Value) -> bool {
    str_of(v, "description").starts_with("class-layer: ")
}

fn layer(group: &str, kind: &str) -> Vec<Value> {
    vectors(group).into_iter().filter(|v| is_layer(v) && str_of(v, "kind") == kind).collect()
}

fn env_of(v: &Value) -> ClassEnv {
    let env = v.get("env").unwrap();
    // the class layer's class vectors all state `env.definer`
    let definer =
        env.get("definer").and_then(Value::as_str).unwrap_or_else(|| panic!("{}: env.definer", str_of(v, "id")));
    let mut out = ClassEnv::new(definer);
    if let Some(Value::Array(ms)) = env.get("generated") {
        out.allow_generated(&ms.iter().filter_map(Value::as_str).collect::<Vec<_>>());
    }
    if let Some(Value::Array(a)) = env.get("functions") {
        for f in a {
            out.insert_function(
                FunctionDescriptor::from_value(f).unwrap_or_else(|e| panic!("{}: {e}", str_of(v, "id"))),
            );
        }
    }
    if let Some(Value::Array(a)) = env.get("classes") {
        for c in a {
            out.insert_class(ClassDescriptor::from_value(c).unwrap_or_else(|e| panic!("{}: {e}", str_of(v, "id"))));
        }
    }
    out
}

#[test]
fn the_layer_vectors_are_in_the_spec_submodule() {
    assert_eq!(layer("class", "class").len(), 3, "valid class-layer class vectors");
    assert_eq!(layer("invalid", "class").len(), 5, "invalid class-layer class vectors");
    assert_eq!(layer("invalid", "function").len(), 1, "the view-false function vector");
}

#[test]
fn the_valid_layer_class_vectors_define_to_their_hash() {
    for v in layer("class", "class") {
        let id = str_of(&v, "id");
        let flat = define_class(str_of(&v, "name"), str_of(&v, "input").as_bytes(), &env_of(&v))
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(String::from_utf8(flat.canonical()).unwrap(), str_of(&v, "flattened"), "{id}");
        assert_eq!(flat.hash(), str_of(&v, "class_hash"), "{id}");
        let back =
            ClassDescriptor::from_json(str_of(&v, "flattened").as_bytes()).unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(back, flat, "{id}");
    }
}

#[test]
fn the_invalid_layer_class_vectors_fail_with_their_code() {
    for v in layer("invalid", "class") {
        let id = str_of(&v, "id");
        let got = define_class(str_of(&v, "name"), str_of(&v, "input").as_bytes(), &env_of(&v));
        assert_eq!(got.err().unwrap_or_else(|| panic!("{id}: accepted")).code().as_str(), str_of(&v, "error"), "{id}");
    }
}

#[test]
fn the_view_false_function_vector_is_a_schema_error() {
    for v in layer("invalid", "function") {
        let id = str_of(&v, "id");
        let got = FunctionDescriptor::from_json(str_of(&v, "input").as_bytes());
        assert_eq!(got.err().unwrap_or_else(|| panic!("{id}: accepted")).code().as_str(), str_of(&v, "error"), "{id}");
    }
}

/// The class layer's `describe` vectors (`vectors/describe/layer-class-inherited.json`, valid; `vectors/invalid/
/// describe-layer-class-inherited-other-method.json`, `E_DESCRIBE`): the describe answer of a class that inherits a method is
/// accepted (SPEC 16.8 step 3: an inherited method's `fn` is `D/<method>`), and one whose entry has another method's `fn_hash`
/// is refused. Since the fresh read of 27 Dec two more: `describe/layer-class-from-parent-linked-from.json` (valid: a class answer with `from_parent` and
/// `linked_from`) and `invalid/describe-layer-function-linked-from.json` (`E_DESCRIBE`: a function answer with `linked_from`). (Written 25 Dec for the fix
/// of core's describe check; the count in `every_describe_vector` moves by these.)
#[test]
fn the_layer_describe_vectors() {
    let mut n = 0;
    for group in ["describe", "invalid"] {
        for v in layer(group, "describe") {
            let id = str_of(&v, "id");
            let mut held = std::collections::BTreeMap::new();
            for (name, d) in v.get("classes").and_then(Value::as_object).unwrap_or(&[]) {
                held.insert(name.clone(), ClassDescriptor::from_value(d).unwrap());
            }
            let got = datumesh_core::check_describe(str_of(&v, "input").as_bytes(), &held);
            if str_of(&v, "id").starts_with("invalid/") || v.get("valid") != Some(&Value::Bool(true)) {
                assert_eq!(
                    got.err().unwrap_or_else(|| panic!("{id}: accepted")).code().as_str(),
                    str_of(&v, "error"),
                    "{id}"
                );
            } else {
                got.unwrap_or_else(|e| panic!("{id}: {e}"));
            }
            n += 1;
        }
    }
    assert_eq!(n, 4, "the four class-layer describe vectors are in the spec submodule");
}
