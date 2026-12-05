//! spec-0.7.3, the units, integer, year and month round (datumesh-spec branch spec-0.7.3; CONTRACT-units-year-integer.md,
//! D136 to D141). Written by the test writer before the implementation.
//!
//! The round's 307 vectors (description prefix `spec-0.7.3: `, outside `decimal/`) are run by kind through the vector
//! runner, so a failure names the kind: 166 of kinds a verifier library runs (`scalar`, `function`, `unit`, `uri`,
//! `slice`, `receipt`) and 141 of the formula evaluator's (`call`, `formula`, `formula-eval`), which datumesh-formula
//! runs. The unit list is checked against every `units-*` block of units.md (727 strings), and the types by name.
//! Everything here fails until datumesh-core knows the types integer, year and month (Type, Scalar, the lexical checks
//! and codes E_CANON_INTEGER, E_CANON_YEAR, E_CANON_MONTH, valid time, the asof default, range extents, range objects)
//! and its generated unit tables are regenerated from units.md (tools/gen_tables.py).

use std::path::Path;

use datumesh_core::json::{self, Value};
use datumesh_core::lexical::is_literal_unit;
use datumesh_core::Type;

fn round_vectors() -> Vec<Value> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/vectors");
    let mut files = Vec::new();
    datumesh_cli::collect(&dir, &mut files).expect("spec/vectors is readable (git submodule update --init)");
    files.sort();
    files
        .iter()
        .map(|f| json::parse(&std::fs::read(f).unwrap()).unwrap())
        .filter(|v| {
            let id = v.get("id").and_then(Value::as_str).unwrap_or("");
            let d = v.get("description").and_then(Value::as_str).unwrap_or("");
            d.starts_with("spec-0.7.3: ") && !id.starts_with("decimal/")
        })
        .collect()
}

fn of_kind(kind: &str) -> Vec<Value> {
    round_vectors().into_iter().filter(|v| v.get("kind").and_then(Value::as_str) == Some(kind)).collect()
}

fn run_kind(kind: &str, count: usize) {
    let vs = of_kind(kind);
    assert_eq!(vs.len(), count, "the round's {kind} vectors (spec submodule at the branch spec-0.7.3)");
    let failures: Vec<String> = vs
        .iter()
        .filter_map(|v| {
            let p = datumesh_cli::check_vector(v);
            (!p.is_empty()).then(|| format!("{}: {}", v.get("id").and_then(Value::as_str).unwrap_or(""), p.join("; ")))
        })
        .collect();
    assert!(failures.is_empty(), "{} of {count} {kind} vectors fail:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn the_round_has_307_vectors() {
    let vs = round_vectors();
    assert_eq!(vs.len(), 307);
    let formula = vs
        .iter()
        .filter(|v| matches!(v.get("kind").and_then(Value::as_str), Some("call" | "formula" | "formula-eval")))
        .count();
    assert_eq!(formula, 141, "call, formula and formula-eval: the formula library's");
}

#[test]
fn scalar_vectors() {
    run_kind("scalar", 39);
}

#[test]
fn function_vectors() {
    run_kind("function", 98);
}

#[test]
fn unit_vectors() {
    run_kind("unit", 7);
}

#[test]
fn uri_vectors() {
    run_kind("uri", 10);
}

#[test]
fn slice_vectors() {
    run_kind("slice", 5);
}

#[test]
fn receipt_vectors() {
    run_kind("receipt", 7);
}

#[test]
fn the_nine_types_by_name() {
    for (name, valid_time) in [("integer", false), ("year", true), ("month", true)] {
        let t = Type::from_name(name).unwrap_or_else(|| panic!("{name} is a type (SPEC 3.8, 3.9)"));
        assert_eq!(t.as_str(), name);
        assert_eq!(t.may_be_valid_time(), valid_time, "{name}: valid time (SPEC 7)");
    }
    assert!(Type::from_name("int").is_none());
}

fn blocks(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with("```units-") {
            inside = true;
        } else if inside && line.starts_with("```") {
            inside = false;
        } else if inside {
            out.extend(line.split_whitespace().map(String::from));
        }
    }
    out
}

#[test]
fn every_listed_unit_is_a_literal() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/units.md");
    let all = blocks(&std::fs::read_to_string(path).unwrap());
    assert_eq!(all.len(), 727, "units.md lists 727 strings (spec-0.7.3)");
    let missing: Vec<&String> = all.iter().filter(|u| !is_literal_unit(u)).collect();
    assert!(missing.is_empty(), "{} listed units are not literals here: {missing:?}", missing.len());
}

#[test]
fn units_left_out() {
    // units.md 2.7: never listed.
    for u in
        ["MT", "mt", "T", "S", "H", "l", "ppt", "a_j", "Cel", "%", "kW.h", "har", "Gkg", "Mt CO2", "kg/a", "\u{b5}m"]
    {
        assert!(!is_literal_unit(u), "{u} is not a unit");
    }
}
