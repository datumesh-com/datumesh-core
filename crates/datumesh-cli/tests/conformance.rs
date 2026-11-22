//! Test 1: every vector in spec/vectors passes (valid: all outputs equal; invalid: exact code).
//!
//! Since spec-0.4.0 the vectors include kinds for formula evaluators (`formula`, `formula-eval`,
//! `excel`, `decimal`, `call`; SPEC 11), which a verifier library does not run: 818 of the 1474
//! vectors of spec-0.5.0 apply (the kinds `licence`, `entitlement`, and since spec-0.5.0 `class`,
//! `normalisation`, `key`, `describe` and `define` included), and the runner reports the others as skipped (656).
//! spec-0.6.0 adds 95 vectors: 84 of the kinds a verifier runs (`receipt`, `envelope` with request
//! `overrides` and `solve`, `describe` including the function answer, `mesh`) and 11 `call`, which
//! stay skipped: 902 run, 667 skipped. spec-0.6.1 adds 142: 122 of the kinds a verifier runs (`cell`,
//! `uri`, `define`, `function`, `describe` with `publisher`, `envelope`, `receipt`, `class`, `jcs`) and
//! 20 `formula` and `formula-eval`, which stay skipped: 1024 run, 687 skipped. spec-0.6.2 adds 159: 124
//! of the kinds a verifier runs (`function`, `unit`, `licence`, `entitlement`, `receipt`, `envelope`) and 35
//! `formula` and `formula-eval`, which stay skipped: 1148 run, 722 skipped. The classes round (datumesh-spec-cr
//! ba988ea) adds 190 new vectors and rewrites 2 `formula` ones: 129 of the kinds a verifier runs (`function`, `class`,
//! `normalisation`, `describe`, `envelope`, and the new kind `find-result`) and 61 `call` and `formula`, which stay
//! skipped: 1277 run, 783 skipped. The 0.7 round (datumesh-spec-cr 8ca67ea, spec-0.7.0 draft) adds 74 vectors: 65 of the
//! kinds a verifier runs (19 `receipt` with withdrawals, 38 `envelope` with withdrawals and slice `members`, 8 `jcs`
//! test case ids) and 9 `formula-eval`, which stay skipped: 1342 run, 792 skipped.

use std::path::{Path, PathBuf};

use datumesh_core::json;

fn vectors() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/vectors");
    let mut files = Vec::new();
    datumesh_cli::collect(&dir, &mut files).expect("spec/vectors is readable (git submodule update --init)");
    files.sort();
    files
}

/// The kinds for formula evaluators, not for verifier libraries (SPEC 11, spec-0.4.0).
const FORMULA_KINDS: [&str; 5] = ["formula", "formula-eval", "excel", "decimal", "call"];

#[test]
fn every_vector_passes() {
    let files = vectors();
    assert_eq!(
        files.len(),
        2139,
        "spec-0.7.0 draft (3fa35db) has 2139 vectors: 2060 of the classes round (ba988ea), 75 of the 0.7 round (8ca67ea) and 4 of 938621d/4196c5a (2 receipt, 2 formula-eval)"
    );
    let mut failures = Vec::new();
    let mut applicable = 0;
    for f in &files {
        let v = json::parse(&std::fs::read(f).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        if FORMULA_KINDS.contains(&v.get("kind").and_then(json::Value::as_str).unwrap_or("")) {
            continue;
        }
        applicable += 1;
        let problems = datumesh_cli::check_vector(&v);
        if !problems.is_empty() {
            failures.push(format!("{}: {}", f.display(), problems.join("; ")));
        }
    }
    assert_eq!(applicable, 1345, "vectors a verifier library runs");
    assert_eq!(files.len() - applicable, 794, "vectors skipped: the kinds for formula evaluators");
    assert!(failures.is_empty(), "{} of {applicable} vectors fail:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn run_line_output_shape() {
    // Exactly the SPEC 11 output fields: id, error, then the kind's outputs.
    let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/vectors/keyid/rates-2020.json");
    let v = json::parse(&std::fs::read(f).unwrap()).unwrap();
    let out = datumesh_cli::run(&v).unwrap();
    let names: Vec<&str> = out.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(names, ["key_id"]);
}

/// `find-result` (the classes round) is a kind a verifier runs: it is not among the skipped kinds, and a result
/// that breaks a facets rule is `E_DESCRIBE`, not an unknown kind.
#[test]
fn find_result_is_a_kind_the_runner_knows() {
    assert!(!FORMULA_KINDS.contains(&"find-result"));
    assert!(!datumesh_cli::SKIPPED_KINDS.contains(&"find-result"));
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/vectors");
    let mut n = 0;
    for id in ["describe/find-result-facets", "invalid/describe-find-result-facets-unsorted"] {
        let f = dir.join(format!("{id}.json"));
        let v = json::parse(&std::fs::read(&f).unwrap()).unwrap();
        n += 1;
        let out = datumesh_cli::run(&v);
        match v.get("valid") {
            Some(json::Value::Bool(true)) => assert!(out.unwrap().is_empty(), "{id}: no output member"),
            _ => assert_eq!(out.unwrap_err().code_str(), "E_DESCRIBE", "{id}"),
        }
    }
    assert_eq!(n, 2);
}
