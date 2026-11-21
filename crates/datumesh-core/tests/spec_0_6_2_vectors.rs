//! spec-0.6.2 (39d6849): every new vector of the kinds this library runs is run through the public
//! API and compared with its expected result: `function` (units `shares` and `pure`, a rate per
//! `shares`), `unit` (resolution, with a whole-unit argument taking a resolved rate), `licence` (the
//! `public:` form, tier 2, the byte-greatest rule), `entitlement` (`open` for public inputs) and
//! `receipt` (a `public:` licence, the named `test_case`). The `envelope` vectors (the named
//! `test_case`, ordinary stored cells) are run by the all-vector envelope tests and the CLI
//! conformance test. `formula` and `formula-eval` are the formula library's and stay skipped.

mod common;

use common::*;
use datumesh_core::json::Value;
use datumesh_core::{
    check_entitlement, inherit_licence, resolved_unit_value, verify, Declarations, FunctionDescriptor, Manifest,
    Receipt,
};

/// The 159 vectors spec-0.6.2 added, as `(kind, id)`, by `git diff --name-only --diff-filter=A
/// 42979b5 39d6849 -- vectors` (every one of them is new; no vector of spec-0.6.1 changed).
const NEW: [(&str, &str); 159] = [
    ("entitlement", "entitlement/public-open"),
    ("entitlement", "entitlement/public-share-alike-conflict"),
    ("entitlement", "entitlement/public-two-greatest"),
    ("entitlement", "entitlement/public-two-lesser-mismatch"),
    ("entitlement", "entitlement/public-with-cc-by"),
    ("entitlement", "entitlement/public-with-cc-by-mismatch"),
    ("entitlement", "entitlement/public-with-cc0"),
    ("entitlement", "entitlement/public-with-cc0-mismatch"),
    ("entitlement", "entitlement/public-with-restricted-declared"),
    ("entitlement", "entitlement/public-with-restricted-declared-mismatch"),
    ("entitlement", "entitlement/public-with-restricted-undeclared"),
    ("entitlement", "entitlement/public-with-share-alike"),
    ("entitlement", "entitlement/stored-public"),
    ("entitlement", "invalid/entitlement-public-http-receipt"),
    ("entitlement", "invalid/entitlement-public-malformed-receipt"),
    ("envelope", "envelope/test-case-named-counterexample"),
    ("envelope", "envelope/test-case-named-primary"),
    ("envelope", "invalid/envelope-test-case-named-computed"),
    ("envelope", "invalid/envelope-test-case-named-computed-true"),
    ("envelope", "invalid/envelope-test-case-named-relayed"),
    ("formula", "formula/first-by"),
    ("formula", "formula/first-by-round-trip"),
    ("formula", "formula/last-by"),
    ("formula", "formula/last-by-first-by"),
    ("formula", "formula/last-by-group-key"),
    ("formula", "formula/last-by-labelled"),
    ("formula", "formula/last-by-number-by"),
    ("formula", "formula/last-by-positional-star"),
    ("formula", "formula/last-by-round-trip"),
    ("formula", "invalid/formula-first-by-arg-not-open"),
    ("formula", "invalid/formula-first-by-boolean"),
    ("formula", "invalid/formula-last-by-arg-bound"),
    ("formula", "invalid/formula-last-by-arg-not-open"),
    ("formula", "invalid/formula-last-by-arity-one"),
    ("formula", "invalid/formula-last-by-arity-three"),
    ("formula", "invalid/formula-last-by-boolean"),
    ("formula", "invalid/formula-last-by-by-scalar"),
    ("formula", "invalid/formula-last-by-key-type"),
    ("formula", "invalid/formula-last-by-return-slice"),
    ("formula", "invalid/formula-last-by-slice-scalar"),
    ("formula", "invalid/formula-last-by-units-vary"),
    ("formula-eval", "formula-eval/first-by"),
    ("formula-eval", "formula-eval/first-by-group-key"),
    ("formula-eval", "formula-eval/first-by-join-miss"),
    ("formula-eval", "formula-eval/first-by-tie"),
    ("formula-eval", "formula-eval/last-by"),
    ("formula-eval", "formula-eval/last-by-both"),
    ("formula-eval", "formula-eval/last-by-group-at"),
    ("formula-eval", "formula-eval/last-by-group-key"),
    ("formula-eval", "formula-eval/last-by-join-miss"),
    ("formula-eval", "formula-eval/last-by-number-by"),
    ("formula-eval", "formula-eval/last-by-tie"),
    ("formula-eval", "invalid/formula-eval-first-by-all-missing"),
    ("formula-eval", "invalid/formula-eval-last-by-all-missing"),
    ("formula-eval", "invalid/formula-eval-last-by-empty-by"),
    ("function", "function/test-case-named"),
    ("function", "function/unit-argument-as-filed"),
    ("function", "function/unit-pure"),
    ("function", "function/unit-pure-argument"),
    ("function", "function/unit-rate-arg-per-arg"),
    ("function", "function/unit-rate-arg-per-shares"),
    ("function", "function/unit-rate-per-shares"),
    ("function", "function/unit-shares"),
    ("function", "function/unit-shares-argument"),
    ("function", "invalid/function-unit-pure-capital"),
    ("function", "invalid/function-unit-rate-of-pure"),
    ("function", "invalid/function-unit-rate-of-shares"),
    ("function", "invalid/function-unit-rate-per-count"),
    ("function", "invalid/function-unit-rate-per-index"),
    ("function", "invalid/function-unit-rate-per-pure"),
    ("function", "invalid/function-unit-rate-shares-both"),
    ("function", "invalid/function-unit-shares-capital"),
    ("function", "invalid/function-unit-shares-per-string"),
    ("function", "invalid/function-unit-shares-singular"),
    ("licence", "invalid/licence-public-bare-https"),
    ("licence", "invalid/licence-public-double"),
    ("licence", "invalid/licence-public-http"),
    ("licence", "invalid/licence-public-leading-space"),
    ("licence", "invalid/licence-public-mesh-licence"),
    ("licence", "invalid/licence-public-no-colon"),
    ("licence", "invalid/licence-public-no-url"),
    ("licence", "invalid/licence-public-non-ascii"),
    ("licence", "invalid/licence-public-space"),
    ("licence", "invalid/licence-public-spdx"),
    ("licence", "invalid/licence-public-too-long"),
    ("licence", "invalid/licence-public-uppercase"),
    ("licence", "licence/public-alone"),
    ("licence", "licence/public-cc-by"),
    ("licence", "licence/public-cc-by-sa"),
    ("licence", "licence/public-cc0"),
    ("licence", "licence/public-cc0-pddl"),
    ("licence", "licence/public-cc0-public-cc-by"),
    ("licence", "licence/public-max-length"),
    ("licence", "licence/public-mit"),
    ("licence", "licence/public-no-inputs-own"),
    ("licence", "licence/public-odbl"),
    ("licence", "licence/public-own-licence"),
    ("licence", "licence/public-pddl"),
    ("licence", "licence/public-restricted-declaration-closed"),
    ("licence", "licence/public-restricted-declared"),
    ("licence", "licence/public-restricted-declared-first"),
    ("licence", "licence/public-restricted-two-different"),
    ("licence", "licence/public-restricted-undeclared"),
    ("licence", "licence/public-share-alike-two-ids"),
    ("licence", "licence/public-share-alike-with-restricted"),
    ("licence", "licence/public-share-alike-with-restricted-undeclared"),
    ("licence", "licence/public-three-different"),
    ("licence", "licence/public-twice"),
    ("licence", "licence/public-two-different"),
    ("licence", "licence/public-two-different-prefix"),
    ("licence", "licence/public-two-different-reversed"),
    ("licence", "licence/public-two-different-with-cc-by"),
    ("licence", "licence/public-two-different-with-cc0"),
    ("receipt", "invalid/receipt-licence-public-bare-https"),
    ("receipt", "invalid/receipt-licence-public-double"),
    ("receipt", "invalid/receipt-licence-public-http"),
    ("receipt", "invalid/receipt-licence-public-leading-space"),
    ("receipt", "invalid/receipt-licence-public-no-colon"),
    ("receipt", "invalid/receipt-licence-public-no-url"),
    ("receipt", "invalid/receipt-licence-public-non-ascii"),
    ("receipt", "invalid/receipt-licence-public-space"),
    ("receipt", "invalid/receipt-licence-public-spdx"),
    ("receipt", "invalid/receipt-licence-public-too-long"),
    ("receipt", "invalid/receipt-licence-public-uppercase"),
    ("receipt", "receipt/licence-public"),
    ("receipt", "receipt/licence-public-max-length"),
    ("receipt", "receipt/test-case-named-counterexample"),
    ("receipt", "receipt/test-case-named-true"),
    ("unit", "invalid/unit-arg-unit-double-slash"),
    ("unit", "invalid/unit-arg-unit-empty-of"),
    ("unit", "invalid/unit-arg-unit-empty-per"),
    ("unit", "invalid/unit-arg-unit-lowercase-of"),
    ("unit", "invalid/unit-arg-unit-not-a-unit"),
    ("unit", "invalid/unit-arg-unit-of-not-currency"),
    ("unit", "invalid/unit-arg-unit-per-count"),
    ("unit", "invalid/unit-arg-unit-per-pure"),
    ("unit", "invalid/unit-arg-unit-pure-of"),
    ("unit", "invalid/unit-arg-unit-shares-of"),
    ("unit", "invalid/unit-arg-unit-shares-slash-shares"),
    ("unit", "invalid/unit-arg-unit-two-slashes"),
    ("unit", "invalid/unit-arg-unit-uppercase-shares"),
    ("unit", "invalid/unit-rate-arg-of-rate"),
    ("unit", "invalid/unit-rate-arg-of-shares"),
    ("unit", "invalid/unit-rate-arg-per-count"),
    ("unit", "invalid/unit-rate-arg-per-pure"),
    ("unit", "invalid/unit-rate-arg-per-rate"),
    ("unit", "unit/arg-unit-eur-per-usd"),
    ("unit", "unit/arg-unit-listed-slash-literal"),
    ("unit", "unit/arg-unit-listed-slash-literal-kmh"),
    ("unit", "unit/arg-unit-percent"),
    ("unit", "unit/arg-unit-pure"),
    ("unit", "unit/arg-unit-shares"),
    ("unit", "unit/arg-unit-usd"),
    ("unit", "unit/arg-unit-usd-per-shares"),
    ("unit", "unit/literal-pure"),
    ("unit", "unit/literal-shares"),
    ("unit", "unit/rate-arg-per-currency"),
    ("unit", "unit/rate-arg-per-shares"),
    ("unit", "unit/rate-literal-per-shares"),
];

fn is_new(v: &Value) -> bool {
    NEW.iter().any(|(_, id)| *id == str_of(v, "id"))
}

fn new_vectors(kind: &str) -> Vec<Value> {
    let all: Vec<Value> = vectors_of_kind(kind).into_iter().filter(is_new).collect();
    let want = NEW.iter().filter(|(k, _)| *k == kind).count();
    assert_eq!(all.len(), want, "the new {kind} vectors are all there (spec submodule at 39d6849)");
    all
}

fn assert_all(kind: &str, problems: Vec<String>) {
    assert!(problems.is_empty(), "{} new {kind} vectors fail:\n{}", problems.len(), problems.join("\n"));
}

#[test]
fn the_new_vectors_are_all_there() {
    assert_eq!(NEW.len(), 159);
    let mut ids: Vec<&str> = NEW.iter().map(|(_, id)| *id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 159, "no id twice");
    let skipped = NEW.iter().filter(|(k, _)| matches!(*k, "formula" | "formula-eval")).count();
    assert_eq!(skipped, 35, "21 formula and 14 formula-eval vectors are the formula library's");
    let count = |kind: &str| NEW.iter().filter(|(k, _)| *k == kind).count();
    assert_eq!(
        [count("function"), count("unit"), count("licence"), count("entitlement"), count("receipt"), count("envelope")],
        [19, 31, 39, 15, 15, 5]
    );
}

#[test]
fn the_new_function_vectors() {
    let mut problems = Vec::new();
    for v in new_vectors("function") {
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
fn the_new_unit_vectors() {
    let mut problems = Vec::new();
    for v in new_vectors("unit") {
        let id = str_of(&v, "id");
        let input = datumesh_core::json::parse(str_of(&v, "input").as_bytes()).unwrap();
        let d = input.get("descriptor").unwrap();
        let c = input.get("cell").unwrap();
        match (is_valid(&v), resolved_unit_value(d, c)) {
            (true, Ok(u)) => {
                if u.as_deref() != Some(str_of(&v, "unit")) {
                    problems.push(format!("{id}: unit {u:?}, want {}", str_of(&v, "unit")));
                }
            }
            (true, Err(e)) => problems.push(format!("{id}: expected success, got {e}")),
            (false, Err(e)) if e.code_str() == str_of(&v, "error") => {}
            (false, other) => problems.push(format!("{id}: expected {}, got {:?}", str_of(&v, "error"), other.err())),
        }
    }
    assert_all("unit", problems);
}

#[test]
fn the_new_licence_vectors() {
    let mut problems = Vec::new();
    for v in new_vectors("licence") {
        let id = str_of(&v, "id");
        let Some(Value::Array(ls)) = v.get("licences") else { panic!("licences") };
        let licences: Vec<&str> = ls.iter().filter_map(Value::as_str).collect();
        let decl = Declarations::from_value(v.get("declarations").unwrap()).unwrap();
        // 8.5's arguments are checked first, as the CLI runner does: the input licences, then the
        // mesh's own.
        let checked = licences
            .iter()
            .try_for_each(|l| datumesh_core::lexical::check_licence(l, "$.licences"))
            .and_then(|()| datumesh_core::lexical::check_licence(str_of(&v, "mesh_licence"), "$.mesh_licence"));
        if is_valid(&v) {
            if let Err(e) = checked {
                problems.push(format!("{id}: expected success, got {e}"));
                continue;
            }
            let got = inherit_licence(
                &licences,
                Some(&decl),
                str_of(&v, "fn"),
                str_of(&v, "issued"),
                str_of(&v, "mesh_licence"),
            );
            if got.licence.as_deref() != v.get("licence").and_then(Value::as_str)
                || got.reason.as_str() != str_of(&v, "reason")
            {
                problems.push(format!("{id}: got {:?} {}", got.licence, got.reason.as_str()));
            }
        } else {
            match checked {
                Err(e) if e.code_str() == str_of(&v, "error") => {}
                other => problems.push(format!("{id}: expected {}, got {:?}", str_of(&v, "error"), other.err())),
            }
        }
    }
    assert_all("licence", problems);
}

fn input_licences(r: &Receipt, v: &Value) -> Result<Vec<String>, String> {
    let receipt = |h: &str| -> Result<String, String> {
        let text = v.get("receipts").and_then(|m| m.get(h)).and_then(Value::as_str).ok_or("no receipt")?;
        Ok(Receipt::from_json(text.as_bytes()).map_err(|e| e.to_string())?.licence().to_string())
    };
    let mut out = Vec::new();
    for e in r.inputs() {
        if e.starts_with("slice:") {
            let text = v.get("manifests").and_then(|m| m.get(e)).and_then(Value::as_str).ok_or("no manifest")?;
            let m = Manifest::from_value(&datumesh_core::json::parse(text.as_bytes()).unwrap())
                .map_err(|e| e.to_string())?;
            for h in m.members() {
                out.push(receipt(h)?);
            }
        } else {
            out.push(receipt(e)?);
        }
    }
    Ok(out)
}

#[test]
fn the_new_entitlement_vectors() {
    let mut problems = Vec::new();
    for v in new_vectors("entitlement") {
        let id = str_of(&v, "id");
        let parsed = Receipt::from_json(str_of(&v, "input").as_bytes());
        if !is_valid(&v) {
            match parsed {
                Err(e) if e.code_str() == str_of(&v, "error") => {}
                other => problems.push(format!("{id}: expected {}, got {:?}", str_of(&v, "error"), other.err())),
            }
            continue;
        }
        let r = match parsed {
            Ok(r) => r,
            Err(e) => {
                problems.push(format!("{id}: receipt: {e}"));
                continue;
            }
        };
        let ks = keys(&v);
        let host = r.cell().ns.split('/').next().unwrap().to_string();
        let l = match input_licences(&r, &v) {
            Ok(l) => l,
            Err(e) => {
                problems.push(format!("{id}: input receipts: {e}"));
                continue;
            }
        };
        let got = check_entitlement(&r, &l, ks.get_document(&host).unwrap()).unwrap();
        if got.entitled != (v.get("entitled") == Some(&Value::Bool(true)))
            || got.reason.as_str() != str_of(&v, "reason")
        {
            problems.push(format!("{id}: got {} {}", got.entitled, got.reason.as_str()));
        }
    }
    assert_all("entitlement", problems);
}

#[test]
fn the_new_receipt_vectors() {
    let mut problems = Vec::new();
    for v in new_vectors("receipt") {
        let id = str_of(&v, "id");
        let r = verify(str_of(&v, "input").as_bytes(), &keys(&v), None, None);
        if is_valid(&v) {
            if !r.ok {
                problems.push(format!("{id}: {r:?}"));
            } else if r.level.map(|l| l.as_str()) != Some(str_of(&v, "level")) {
                problems.push(format!("{id}: level {:?}", r.level));
            }
        } else if r.ok || r.code.map(|c| c.as_str()) != Some(str_of(&v, "error")) {
            problems.push(format!("{id}: expected {}, got {:?}", str_of(&v, "error"), r.code));
        }
    }
    assert_all("receipt", problems);
}
