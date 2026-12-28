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
//! test case ids) and 9 `formula-eval`, which stay skipped: 1342 run, 792 skipped. spec-0.7.1 (the branch spec-0.7.1 at
//! 0edfd28, not yet released) adds 161: 43 of the kinds a verifier runs (`envelope`, `describe`, `find-result`, `mesh`) and
//! 118 of kinds it does not: the kinds of a host of plain files (`files`, `files-bindings`, `files-versions`,
//! `files-members`, `catalog`, `asof-pick`), checked by the spec's tools/files.py (a verifier verifies given receipts and
//! resolves no names; CONTRACT-spec-0.7.1 S7, F2.6), and `key-not-held`, the body of the reference mesh's convenience
//! routes, carried by no protocol envelope (S8, 5.6): 1388 run, 912 skipped. spec-0.7.2 (72593ea) adds none. spec-0.7.3
//! (the branch spec-0.7.3, not yet released) adds 360: the 53 `decimal/sample-*` of the X round, skipped, and the 307 of
//! the units, integer, year and month round, 166 of the kinds a verifier runs (`scalar`, `function`, `unit`, `uri`,
//! `slice`, `receipt`) and 141 `call`, `formula` and `formula-eval`, skipped: 1554 run, 1106 skipped.

use std::path::{Path, PathBuf};

use datumesh_core::json;

fn vectors() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/vectors");
    let mut files = Vec::new();
    datumesh_cli::collect(&dir, &mut files).expect("spec/vectors is readable (git submodule update --init)");
    files.sort();
    files
}

/// The kinds for formula evaluators, not for verifier libraries (SPEC 11, spec-0.4.0). The class layer's `subclass` kind (what
/// defining a subclass makes, 16.3: run by datumesh-formula) is one of them, and so is `checks` (the checks beside a figure,
/// 16.10, provisional: they need the figure evaluated; run by datumesh-formula through the engine).
const FORMULA_KINDS: [&str; 7] = ["formula", "formula-eval", "excel", "decimal", "call", "subclass", "checks"];

/// spec-0.7.1: the kinds of a host of plain files (9.10), checked by the spec's tools/files.py, not by verifier
/// libraries (CONTRACT-spec-0.7.1 S7, F2.6), and the convenience-route body `key-not-held` (S8, 5.6).
const FILES_KINDS: [&str; 7] =
    ["files", "files-bindings", "files-versions", "files-members", "catalog", "asof-pick", "key-not-held"];

fn skipped_kind(kind: &str) -> bool {
    FORMULA_KINDS.contains(&kind) || FILES_KINDS.contains(&kind)
}

#[test]
fn every_vector_passes() {
    let files = vectors();
    assert_eq!(
        files.len(),
        3158,
        "spec-0.7.3 (not yet released) has 2660 vectors: the 2300 of spec-0.7.1 and 0.7.2, 53 decimal samples and 307 new; 117 of the class layer; and 21 of the what-if lists round (datumesh-spec-many, branch what-if-many: the kind `whatif-cells`); and 14 of the fresh read of the joined text; and 65 of the word that stops (provisional, spec a71eed1: 4 envelope, 9 invalid envelope, 10 formula, 10 formula-eval, 14 invalid formula, 18 invalid formula-eval); and 81 of the rows by value (provisional, spec branch where at 700c214: 3 slice, 5 invalid slice, 2 receipt, 2 invalid receipt, 15 entitlement, 3 formula, 10 invalid formula, 37 formula-eval, 4 invalid formula-eval); and 144 of the checks beside a figure (provisional, spec branch checks at 665ff23: 71 checks, 1 invalid checks, 8 class, 17 invalid class, 1 subclass, 1 invalid subclass, 1 describe, 1 invalid describe, 12 envelope, 28 invalid envelope, 1 batch, 2 whatif-cells; and 56 of the what-if that reaches every list (provisional, spec branch whatif at 9955f94: 34 checks, 13 invalid checks, 3 mesh, 6 whatif-cells more: 16 of the new cells, less the 10 of the missed lists))"
    );
    let mut failures = Vec::new();
    let mut applicable = 0;
    for f in &files {
        let v = json::parse(&std::fs::read(f).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
        if skipped_kind(v.get("kind").and_then(json::Value::as_str).unwrap_or("")) {
            continue;
        }
        applicable += 1;
        let problems = datumesh_cli::check_vector(&v);
        if !problems.is_empty() {
            failures.push(format!("{}: {}", f.display(), problems.join("; ")));
        }
    }
    assert_eq!(
        applicable, 1718,
        "vectors a verifier library runs (1554, 14 of the class layer: 8 class, 1 function, 3 receipt, 2 describe; the 21 `whatif-cells` of the what-if lists round; and 10 of the fresh read: 2 envelope, 4 invalid envelope, 2 describe, 2 whatif-cells; and 13 of the word that stops: 4 envelope, 9 invalid envelope; and 27 of the rows by value: 3 slice, 5 invalid slice, 2 receipt, 2 invalid receipt, 15 entitlement; and 70 of the checks beside a figure: 8 class, 17 invalid class, 1 describe, 1 invalid describe, 12 envelope, 28 invalid envelope, 1 batch, 2 whatif-cells; and 9 of the what-if that reaches every list: 3 mesh, 6 whatif-cells more)"
    );
    assert_eq!(
        files.len() - applicable,
        1440,
        "vectors skipped: the formula-evaluator kinds (988, and 103 of the class layer: formula, formula-eval, subclass; and 4 of the fresh read: 3 formula-eval, 1 formula; and 52 of the word that stops: 10 formula, 10 formula-eval, 14 invalid formula, 18 invalid formula-eval; and 54 of the rows by value: 3 formula, 10 invalid formula, 37 formula-eval, 4 invalid formula-eval; and 74 of the checks beside a figure: 71 checks, 1 invalid checks, 1 subclass, 1 invalid subclass) and spec-0.7.1's files-host and key-not-held kinds (118; and 47 `checks` of the what-if that reaches every list)"
    );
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

/// spec-0.7.1: the files-host kinds and `key-not-held` are not a verifier library's; the runner lists them with the
/// formula-evaluator kinds in `SKIPPED_KINDS`, gives every skipped kind its reason in `SKIP_REASONS` (kind, reason),
/// the files kinds' and `key-not-held`'s naming the reference checker tools/files.py, and skips every such vector.
#[test]
fn the_files_kinds_and_key_not_held_are_skipped_with_a_reason() {
    let mut want: Vec<&str> = FORMULA_KINDS.iter().chain(FILES_KINDS.iter()).copied().collect();
    want.sort_unstable();
    let mut skipped: Vec<&str> = datumesh_cli::SKIPPED_KINDS.to_vec();
    skipped.sort_unstable();
    assert_eq!(skipped, want);
    let mut with_reason = Vec::new();
    for &(kind, reason) in datumesh_cli::SKIP_REASONS.iter() {
        assert!(!reason.trim().is_empty(), "{kind}: a reason");
        if FILES_KINDS.contains(&kind) {
            assert!(reason.contains("tools/files.py"), "{kind}: {reason}");
        }
        with_reason.push(kind);
    }
    with_reason.sort_unstable();
    assert_eq!(with_reason, want);
    let mut n = 0;
    for f in vectors() {
        let v = json::parse(&std::fs::read(&f).unwrap()).unwrap();
        if FILES_KINDS.contains(&v.get("kind").and_then(json::Value::as_str).unwrap_or("")) {
            assert!(datumesh_cli::skipped(&v), "{}", f.display());
            n += 1;
        }
    }
    assert_eq!(n, 118);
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
