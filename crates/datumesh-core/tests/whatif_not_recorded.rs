//! SPEC 5.9, "The cells that are new" (provisional): the form of an item's `not_recorded` and `not_recorded_total` in the answer to a
//! `whatif` request of several cells, through the public API only ([`check_whatif_cells`], [`check_batch`]); and the mesh
//! document's `whatif` (9.6).
//!
//! The bodies are the vectors `whatif-cells/layer-not-recorded*`, read from the spec submodule, with the two members of one item
//! replaced or removed. A bad one refuses the whole answer, not only its item.

mod common;

use common::{keys, spec, str_of};
use datumesh_core::json::{self, Value};
use datumesh_core::{
    check_answer, check_batch, check_whatif_cells, Answer, Batch, ErrorCode, Keys, MeshDoc, Request, Result,
};

/// The vector `whatif-cells/<name>.json`.
fn vector(name: &str) -> Value {
    let f = spec("vectors/whatif-cells").join(format!("{name}.json"));
    json::parse(&std::fs::read(f).expect("spec submodule present")).unwrap()
}

/// The request descriptions of the vector's cells (the same overrides and asof), each with the text sent.
fn asked(v: &Value) -> Vec<(String, Request)> {
    let overrides = v.get("overrides").unwrap();
    let asof = v.get("asof").and_then(Value::as_str);
    let Some(Value::Array(cells)) = v.get("cells") else { panic!("cells") };
    cells
        .iter()
        .map(|c| {
            let r = Request::new(str_of(c, "cell_id"), asof).and_then(|r| r.with_whatif(overrides, None)).unwrap();
            (str_of(c, "request").to_string(), r)
        })
        .collect()
}

/// The vector's answer as items.
fn items(v: &Value) -> Vec<Value> {
    let Value::Array(items) = json::parse(str_of(v, "input").as_bytes()).unwrap() else { panic!("an array") };
    items
}

/// The vector's items, those members of item `at` that are `not_recorded` or `not_recorded_total` replaced by `members`.
fn items_with(v: &Value, at: usize, members: &[(&str, &str)]) -> Vec<Value> {
    let mut items = items(v);
    let Value::Object(m) = &mut items[at] else { panic!("an item") };
    m.retain(|(k, _)| !k.starts_with("not_recorded"));
    m.extend(members.iter().map(|(k, text)| (k.to_string(), json::parse(text.as_bytes()).unwrap())));
    items
}

fn run_items(v: &Value, items: Vec<Value>) -> Result<Batch> {
    let asked = asked(v);
    let cells: Vec<(&str, Request)> = asked.iter().map(|(t, r)| (t.as_str(), r.clone())).collect();
    check_whatif_cells(200, &Value::Array(items).to_jcs(), &keys(v), &cells).expect("a valid request description")
}

fn answers(b: Result<Batch>) -> Vec<Answer> {
    match b {
        Ok(Batch::Items(items)) => items.into_iter().map(|i| i.unwrap()).collect(),
        other => panic!("{other:?}"),
    }
}

fn envelope_error(r: Result<Batch>, what: &str) {
    match r {
        Err(e) => assert_eq!(e.code_str(), "E_ENVELOPE", "{what}: {e}"),
        Ok(b) => panic!("{what}: the whole answer is refused, got {b:?}"),
    }
}

/// `n` calls as the JSON text of an array.
fn calls(n: usize) -> String {
    let texts: Vec<String> = (1..=n).map(|i| format!("\"a.example/f(n: {i})\"")).collect();
    format!("[{}]", texts.join(","))
}

/// Every valid vector: each item's calls are handed on as sent, in the order sent, with the total when it has one. The two are
/// no members of the envelope, and take nothing from the rest of the answer.
#[test]
fn the_calls_are_handed_on_in_the_answer() {
    for (name, count, total) in [
        ("layer-not-recorded", 1, None),
        ("layer-not-recorded-order", 2, None),
        ("layer-not-recorded-ten", 10, None),
        ("layer-not-recorded-total", 10, Some(25)),
    ] {
        let v = vector(name);
        let sent = items(&v);
        let without: Vec<Value> = items_with(&v, 0, &[]).drain(..1).chain(items_with(&v, 1, &[]).drain(1..)).collect();
        let (got, bare) = (answers(run_items(&v, sent.clone())), answers(run_items(&v, without)));
        assert_eq!(got.len(), 2, "{name}");
        for ((mut a, b), item) in got.into_iter().zip(bare).zip(&sent) {
            let Some(Value::Array(texts)) = item.get("not_recorded") else {
                panic!("{name}: the item has not_recorded")
            };
            let texts: Vec<&str> = texts.iter().map(|t| t.as_str().unwrap()).collect();
            assert_eq!(a.not_recorded, texts, "{name}");
            assert_eq!((a.not_recorded.len(), a.not_recorded_total), (count, total), "{name}");
            assert!(!String::from_utf8(a.to_json()).unwrap().contains("not_recorded"), "{name}: not in the envelope");
            assert!(b.not_recorded.is_empty() && b.not_recorded_total.is_none(), "{name}: absent when no cell is new");
            a.not_recorded.clear();
            a.not_recorded_total = None;
            assert_eq!(a, b, "{name}: nothing else changes");
        }
    }
}

/// The second item is checked as the first is, and answers may differ in what they name.
#[test]
fn each_item_has_its_own() {
    let v = vector("layer-not-recorded");
    let got = answers(run_items(&v, items_with(&v, 1, &[])));
    assert_eq!((got[0].not_recorded.len(), got[1].not_recorded.len()), (1, 0));
    envelope_error(run_items(&v, items_with(&v, 1, &[("not_recorded", "[]")])), "an empty list in the second item");
}

#[test]
fn another_form_is_refused() {
    let v = vector("layer-not-recorded");
    let (nine, ten, eleven) = (calls(9), calls(10), calls(11));
    for (what, members) in [
        ("null", vec![("not_recorded", "null")]),
        ("an object", vec![("not_recorded", "{}")]),
        ("a text", vec![("not_recorded", "\"a.example/f(n: 1)\"")]),
        ("empty", vec![("not_recorded", "[]")]),
        ("an empty call", vec![("not_recorded", "[\"\"]")]),
        ("a number for a call", vec![("not_recorded", "[1]")]),
        ("a call twice", vec![("not_recorded", "[\"a.example/f(n: 1)\",\"a.example/f(n: 1)\"]")]),
        ("eleven", vec![("not_recorded", eleven.as_str())]),
        ("eleven with a total", vec![("not_recorded", eleven.as_str()), ("not_recorded_total", "11")]),
        ("a total alone", vec![("not_recorded_total", "25")]),
        ("a total beside nine", vec![("not_recorded", nine.as_str()), ("not_recorded_total", "25")]),
        ("a total of ten", vec![("not_recorded", ten.as_str()), ("not_recorded_total", "10")]),
        ("a total of none", vec![("not_recorded", ten.as_str()), ("not_recorded_total", "0")]),
        ("a total as text", vec![("not_recorded", ten.as_str()), ("not_recorded_total", "\"25\"")]),
        ("a total with a fraction", vec![("not_recorded", ten.as_str()), ("not_recorded_total", "25.5")]),
        ("a negative total", vec![("not_recorded", ten.as_str()), ("not_recorded_total", "-25")]),
        ("a total that is null", vec![("not_recorded", ten.as_str()), ("not_recorded_total", "null")]),
    ] {
        envelope_error(run_items(&v, items_with(&v, 0, &members)), what);
    }
    let more = [("not_recorded", ten.as_str()), ("not_recorded_total", "11")];
    assert_eq!(
        answers(run_items(&v, items_with(&v, 0, &more)))[0].not_recorded_total,
        Some(11),
        "eleven is more than ten"
    );
}

/// They are of the answer to `cells`: beside an item of a plain batch (5.7), whose item is exactly `{envelope, status}`, they stay
/// refused, and the same batch without them is accepted and gives none.
#[test]
fn beside_an_item_of_a_plain_batch_they_are_refused() {
    let v = vector("layer-not-recorded");
    let reqs: Vec<Request> = asked(&v).into_iter().map(|(_, r)| r).collect();
    let plain = |drop: &[&str]| -> Vec<u8> {
        let mut items = items(&v);
        for item in &mut items {
            let Value::Object(m) = item else { panic!("an item") };
            m.retain(|(k, _)| !drop.contains(&k.as_str()));
        }
        Value::Array(items).to_jcs()
    };
    let got = answers(check_batch(200, &plain(&["request", "not_recorded"]), &keys(&v), &reqs));
    assert!(got.iter().all(|a| a.not_recorded.is_empty() && a.not_recorded_total.is_none()));
    envelope_error(check_batch(200, &plain(&["request"]), &keys(&v), &reqs), "not_recorded in a plain batch");
}

/// The mesh document's `whatif_rule` (9.6): `true` for `"as_if_recorded"` alone, at the top of the document; the endpoint of that name says
/// nothing of it, and no value refuses the document.
#[test]
fn the_mesh_document_says_which_rule_it_follows() {
    let read = |name: &str| {
        let v = json::parse(&std::fs::read(spec("vectors/mesh").join(format!("{name}.json"))).unwrap()).unwrap();
        let body = str_of(v.get("env").unwrap().get("mesh").unwrap().get("https").unwrap(), "body").to_string();
        MeshDoc::from_json(str_of(&v, "host"), body.as_bytes()).unwrap_or_else(|e| panic!("{name}: {e}"))
    };
    for (name, every) in [
        ("whatif-rule-as-if-recorded", true),
        ("whatif-rule-another-word", false),
        ("whatif-rule-not-a-string", false),
        ("whatif", false),
        ("full", false),
    ] {
        assert_eq!(read(name).whatif_as_if_recorded, every, "{name}");
    }
    assert!(read("whatif-rule-another-word").endpoints.contains_key("whatif"));
}

// ---- E_SCHEMA: the answer to a whatif request that is malformed, and a request of no cell -----------------------------------

const SCHEMA_REFUSAL: &[u8] = br#"{"error":"E_SCHEMA","outcome":"bad_request"}"#;

fn whatif_requests() -> Vec<(String, Request)> {
    asked(&vector("layer-not-recorded"))
}

/// `E_SCHEMA` is a code a `bad_request` can carry (for a whatif request): `Answer::bad_request` makes it. Without the change it is
/// refused as a code `bad_request` cannot carry.
#[test]
fn bad_request_can_carry_e_schema() {
    Answer::bad_request(ErrorCode::Schema).unwrap_or_else(|e| panic!("{e}"));
}

/// A 400 with `E_SCHEMA` is accepted as the whole answer to a whatif request of several cells (as a refusal) and to a single
/// request with overrides. Without the change both are `E_ENVELOPE`.
#[test]
fn a_400_e_schema_answers_a_whatif_request() {
    let asked = whatif_requests();
    let cells: Vec<(&str, Request)> = asked.iter().map(|(t, r)| (t.as_str(), r.clone())).collect();
    match check_whatif_cells(400, SCHEMA_REFUSAL, &Keys::new(), &cells).expect("a valid request description") {
        Ok(Batch::Refused(_)) => {}
        other => panic!("{other:?}"),
    }
    let single = &asked[0].1;
    check_answer(400, SCHEMA_REFUSAL, &Keys::new(), single).unwrap_or_else(|e| panic!("{e}"));
}

/// Anywhere else it is `E_ENVELOPE`: in the answer to a batch (5.7) and to a request without overrides. Without the change the
/// second pair would be accepted too, or the first would not be refused for this reason.
#[test]
fn a_400_e_schema_is_refused_beside_no_whatif() {
    let asked = whatif_requests();
    let reqs: Vec<Request> = asked.iter().map(|(_, r)| r.clone()).collect();
    envelope_error(check_batch(400, SCHEMA_REFUSAL, &Keys::new(), &reqs), "a plain batch");
    let v = vector("layer-not-recorded");
    let Some(Value::Array(cells)) = v.get("cells") else { panic!("cells") };
    let plain = Request::new(str_of(&cells[0], "cell_id"), v.get("asof").and_then(Value::as_str)).unwrap();
    match check_answer(400, SCHEMA_REFUSAL, &Keys::new(), &plain) {
        Err(e) => assert_eq!(e.code_str(), "E_ENVELOPE", "{e}"),
        Ok(a) => panic!("a plain request: {a:?}"),
    }
}

/// A 200 answer `[]` to a whatif request of no cell is `E_ENVELOPE`: no 200 answers it.
#[test]
fn a_200_to_a_request_of_no_cell_is_refused() {
    match check_whatif_cells(200, b"[]", &Keys::new(), &[]).expect("a valid request description") {
        Err(e) => assert_eq!(e.code_str(), "E_ENVELOPE", "{e}"),
        Ok(b) => panic!("{b:?}"),
    }
}
