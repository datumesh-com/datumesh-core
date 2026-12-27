//! The word that stops (provisional; SPEC 5.5 `fault` and `stop`, 5.6 `left_out.stops`, 15.12), through the public API only.
//!
//! * the 13 vectors of the word (4 `envelope`, 9 `invalid`), read from the spec submodule, checked, handed on and written back;
//! * `Stopped::new` and `with_cell`: the string rules of 3.5 and the 1024 bytes of a withdrawal's reason;
//! * `Answer::stopped`, the round trip with and without `cell`, and that the fault alone does not read back;
//! * `LeftOut::with_stops`, and `LeftOut::new` refusing the reason that needs its texts;
//! * `Fault::ALL` as it was, `Fault::PROVISIONAL`, and `from_code` finding the new code.
//!
//! Written from the contract and the text of the specification (a71eed1), not from the source.

mod common;

use std::collections::BTreeMap;

use common::{is_valid, keys, str_of, vectors};
use datumesh_core::json::{self, Value};
use datumesh_core::{
    batch_body, check_answer, check_batch, check_envelope_extras, check_slice_answer, Answer, AnswerOutcome, Batch,
    ErrorCode, Fault, Keys, LeftOut, Request, Slice, SlicePage, SliceRequest, Stopped,
};

const TEXT: &str = "The books do not balance: ask difference";
const CELL: &str = "calc.example.net/line(k: 2)";
const NEXT: &str = "https://rates.example.org/slice/x?limit=2&after=00";

fn request() -> Request {
    Request::new(&"a".repeat(64), None).unwrap()
}

fn stopped(text: &str, cell: Option<&str>) -> Stopped {
    let s = Stopped::new(text).unwrap_or_else(|e| panic!("{text:?}: {e}"));
    match cell {
        Some(c) => s.with_cell(c).unwrap(),
        None => s,
    }
}

fn parse(text: &str) -> Value {
    json::parse(text.as_bytes()).unwrap()
}

/// `v` with the member `k` put in place (added when missing).
fn with(v: &Value, k: &str, x: Value) -> Value {
    let Value::Object(m) = v else { panic!("an object") };
    let mut m: Vec<(String, Value)> = m.iter().filter(|(n, _)| n != k).cloned().collect();
    m.push((k.to_string(), x));
    Value::Object(m)
}

/// `v` without the member `k`.
fn without(v: &Value, k: &str) -> Value {
    let Value::Object(m) = v else { panic!("an object") };
    Value::Object(m.iter().filter(|(n, _)| n != k).cloned().collect())
}

fn check(v: &Value) -> Result<Answer, datumesh_core::Error> {
    check_answer(404, &v.to_jcs(), &Keys::new(), &request())
}

fn envelope_error<T: std::fmt::Debug>(r: Result<T, datumesh_core::Error>, what: &str) {
    match r {
        Err(e) => assert_eq!(e.code(), ErrorCode::Envelope, "{what}: {e}"),
        Ok(x) => panic!("{what}: accepted: {x:?}"),
    }
}

fn stop_vectors() -> Vec<Value> {
    let mut all: Vec<Value> =
        vectors("envelope").into_iter().filter(|v| str_of(v, "id").starts_with("envelope/stop-")).collect();
    all.extend(vectors("invalid").into_iter().filter(|v| str_of(v, "id").starts_with("invalid/envelope-stop-")));
    all
}

// ---- the vectors ---------------------------------------------------------------------------------------------------

#[test]
fn the_thirteen_envelope_vectors_of_the_word_are_in_the_submodule() {
    let all = stop_vectors();
    assert_eq!(all.len(), 13);
    assert_eq!(all.iter().filter(|v| is_valid(v)).count(), 4);
    assert!(all.iter().all(|v| str_of(v, "kind") == "envelope"));
}

#[test]
fn every_envelope_vector_of_the_word_checks_as_expected() {
    let mut problems = Vec::new();
    for v in stop_vectors() {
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
                let body = parse(str_of(&v, "input"));
                let s = body.get("stop").unwrap();
                match &a.stop {
                    None => problems.push(format!("{id}: no stop handed on")),
                    Some(got) => {
                        if got.text != str_of(s, "text") {
                            problems.push(format!("{id}: text differs"));
                        }
                        if got.cell.as_deref() != s.get("cell").and_then(Value::as_str) {
                            problems.push(format!("{id}: cell differs"));
                        }
                    }
                }
                if a.fault != Some(Fault::Stop) {
                    problems.push(format!("{id}: fault {:?}", a.fault));
                }
                if a.to_json() != body.to_jcs() {
                    problems.push(format!("{id}: not written back the same"));
                }
            }
            (true, Err(e)) => problems.push(format!("{id}: expected success, got {e}")),
            (false, Err(e)) if e.code_str() == str_of(&v, "error") => {}
            (false, other) => problems.push(format!("{id}: expected {}, got {:?}", str_of(&v, "error"), other.err())),
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// ---- Stopped -------------------------------------------------------------------------------------------------------

#[test]
fn a_text_of_exactly_1024_bytes_is_accepted() {
    let two_bytes = "é".repeat(512);
    assert_eq!(two_bytes.len(), 1024);
    assert_eq!(Stopped::new(&two_bytes).unwrap().text, two_bytes);
    let ascii = "a".repeat(1024);
    assert_eq!(Stopped::new(&ascii).unwrap().text.len(), 1024);
}

#[test]
fn a_text_of_1025_bytes_is_refused() {
    envelope_error(Stopped::new(&format!("{}x", "é".repeat(512))), "1025 bytes");
    envelope_error(Stopped::new(&"a".repeat(1025)), "1025 ascii");
}

#[test]
fn the_limit_counts_bytes_and_not_characters() {
    // 341 euro signs are 1023 bytes: one more byte fits, one more sign does not.
    let euros = "€".repeat(341);
    assert_eq!(euros.len(), 1023);
    assert!(Stopped::new(&format!("{euros}a")).is_ok());
    envelope_error(Stopped::new(&format!("{euros}€")), "1026 bytes in 342 characters");
    // 1024 characters of two bytes are far over, though they are no more than 1024 characters.
    envelope_error(Stopped::new(&"é".repeat(1024)), "2048 bytes");
}

#[test]
fn an_empty_text_is_refused() {
    envelope_error(Stopped::new(""), "empty");
}

#[test]
fn a_control_character_in_the_text_is_refused() {
    for (text, what) in [
        ("one\ntwo", "a line feed"),
        ("one\ttwo", "a tab"),
        ("one\u{0}two", "a nul"),
        ("one\u{1f}two", "U+001F"),
        ("one\u{7f}two", "U+007F"),
        ("one\u{80}two", "U+0080"),
        ("one\u{9f}two", "U+009F"),
    ] {
        envelope_error(Stopped::new(text), what);
    }
}

#[test]
fn a_text_that_is_not_in_normal_form_c_is_refused() {
    // e and a combining acute accent: the composed form is the one the string rules take.
    envelope_error(Stopped::new("cafe\u{301}"), "decomposed");
    assert!(Stopped::new("caf\u{e9}").is_ok());
}

#[test]
fn a_format_character_is_allowed_in_the_text() {
    // 3.5: format characters (a zero width joiner) and private-use characters are allowed.
    assert!(Stopped::new("a\u{200d}b").is_ok());
    assert!(Stopped::new("a\u{e000}b").is_ok());
}

#[test]
fn a_new_stop_has_no_cell_and_with_cell_sets_it() {
    let s = Stopped::new(TEXT).unwrap();
    assert_eq!((s.text.as_str(), s.cell.as_deref()), (TEXT, None));
    let s = s.with_cell(CELL).unwrap();
    assert_eq!((s.text.as_str(), s.cell.as_deref()), (TEXT, Some(CELL)));
}

#[test]
fn an_empty_cell_is_refused() {
    envelope_error(Stopped::new(TEXT).unwrap().with_cell(""), "empty cell");
}

// ---- Answer::stopped -----------------------------------------------------------------------------------------------

#[test]
fn a_stop_with_its_cell_is_written_as_the_vector_has_it_and_read_back() {
    let s = stopped(TEXT, Some(CELL));
    let a = Answer::stopped(s.clone());
    assert_eq!(a.outcome, AnswerOutcome::NotCovered);
    assert_eq!(a.fault, Some(Fault::Stop));
    assert_eq!(a.stop, Some(s));
    assert_eq!(a.status(), 404);
    let want =
        format!(r#"{{"fault":"E_FORMULA_STOP","outcome":"not_covered","stop":{{"cell":"{CELL}","text":"{TEXT}"}}}}"#);
    assert_eq!(String::from_utf8(a.to_json()).unwrap(), want);
    let back = check_answer(404, &a.to_json(), &Keys::new(), &request()).unwrap();
    assert_eq!(back, a);
}

#[test]
fn a_stop_without_a_cell_is_written_with_the_text_alone_and_read_back() {
    let a = Answer::stopped(stopped(TEXT, None));
    let want = format!(r#"{{"fault":"E_FORMULA_STOP","outcome":"not_covered","stop":{{"text":"{TEXT}"}}}}"#);
    assert_eq!(String::from_utf8(a.to_json()).unwrap(), want);
    let back = check_answer(404, &a.to_json(), &Keys::new(), &request()).unwrap();
    assert_eq!(back, a);
    assert_eq!(back.stop.unwrap().cell, None);
}

#[test]
fn a_text_with_quotes_and_non_ascii_letters_comes_back_as_written() {
    let text = "Das Buch \"stimmt\" nicht: Überschuss \u{20ac} 5";
    let a = Answer::stopped(stopped(text, Some(CELL)));
    let back = check_answer(404, &a.to_json(), &Keys::new(), &request()).unwrap();
    assert_eq!(back.stop.unwrap().text, text);
}

#[test]
fn the_longest_text_goes_through_the_json_and_back() {
    let text = "é".repeat(512);
    let a = Answer::stopped(stopped(&text, None));
    let back = check_answer(404, &a.to_json(), &Keys::new(), &request()).unwrap();
    assert_eq!(back.stop.unwrap().text, text);
}

#[test]
fn the_fault_alone_does_not_read_back() {
    let a = Answer::not_covered().with_fault(Fault::Stop);
    assert_eq!(a.stop, None);
    envelope_error(check_answer(404, &a.to_json(), &Keys::new(), &request()), "E_FORMULA_STOP without stop");
}

#[test]
fn a_stop_without_the_fault_is_refused() {
    let good = parse(&String::from_utf8(Answer::stopped(stopped(TEXT, Some(CELL))).to_json()).unwrap());
    envelope_error(check(&without(&good, "fault")), "stop and no fault");
    envelope_error(check(&with(&good, "fault", Value::String("E_FORMULA_DIV_ZERO".into()))), "stop with another fault");
    envelope_error(check(&with(&good, "fault", Value::String("E_FORMULA_ABSENT".into()))), "stop with absent");
    envelope_error(check(&with(&good, "fault", Value::String("E_WHATIF_NO_SOLUTION".into()))), "stop with no solution");
}

#[test]
fn the_members_of_a_stop_are_checked() {
    let good = parse(&String::from_utf8(Answer::stopped(stopped(TEXT, Some(CELL))).to_json()).unwrap());
    let with_stop = |s: &str| with(&good, "stop", parse(s));
    check(&good).unwrap();
    envelope_error(check(&with_stop(r#"{"cell":"x(k: 1)"}"#)), "no text");
    envelope_error(check(&with_stop(r#"{"text":""}"#)), "empty text");
    envelope_error(check(&with_stop(r#"{"text":"a","cell":""}"#)), "empty cell");
    envelope_error(check(&with_stop(r#"{"text":"a","cell":7}"#)), "a cell that is a number");
    envelope_error(check(&with_stop(r#"{"text":"a","cell":null}"#)), "a cell that is null");
    envelope_error(check(&with_stop(r#"{"text":5}"#)), "a text that is a number");
    envelope_error(check(&with_stop(r#"{"text":"a","at":"2026-02-01T00:00:00.000000Z"}"#)), "another member");
    envelope_error(check(&with_stop(r#""The books""#)), "a string");
    envelope_error(check(&with_stop(r#"["a"]"#)), "an array");
    envelope_error(check(&with_stop("{}")), "an empty object");
    envelope_error(check(&with_stop(&format!(r#"{{"text":"{}"}}"#, "a".repeat(1025)))), "text of 1025 bytes");
    envelope_error(check(&with_stop(r#"{"text":"one\ntwo"}"#)), "a line feed");
}

#[test]
fn a_stop_beside_another_outcome_is_refused() {
    let body = br#"{"error":"E_EVAL_UNAVAILABLE","outcome":"error","stop":{"text":"a"}}"#;
    envelope_error(check_answer(503, body, &Keys::new(), &request()), "an error answer");
}

#[test]
fn the_envelope_extras_hand_the_stop_on() {
    let s = stopped(TEXT, Some(CELL));
    let a = Answer::stopped(s.clone());
    let (_, extras) = check_envelope_extras(404, &a.to_json(), &Keys::new(), &request()).unwrap();
    assert_eq!(extras.fault, Some(Fault::Stop));
    assert_eq!(extras.stop, Some(s));
    let (_, extras) =
        check_envelope_extras(404, &Answer::stopped(stopped(TEXT, None)).to_json(), &Keys::new(), &request()).unwrap();
    assert_eq!(extras.stop.map(|s| s.cell), Some(None));
}

#[test]
fn an_ordinary_fault_has_no_stop_in_the_extras() {
    let a = Answer::not_covered().with_fault(Fault::DivZero);
    let (_, extras) = check_envelope_extras(404, &a.to_json(), &Keys::new(), &request()).unwrap();
    assert_eq!(extras.fault, Some(Fault::DivZero));
    assert_eq!(extras.stop, None);
}

#[test]
fn an_item_of_a_batch_carries_its_stop() {
    let a = Answer::stopped(stopped(TEXT, Some(CELL)));
    let b = Answer::stopped(stopped("Another text", None));
    let c = Answer::not_covered().with_fault(Fault::Absent);
    let body = batch_body(&[(404, a.clone()), (404, b.clone()), (404, c.clone())]);
    let requests = vec![request(), request(), request()];
    let Batch::Items(items) = check_batch(200, &body, &Keys::new(), &requests).unwrap() else { panic!("items") };
    assert_eq!(items.len(), 3);
    assert_eq!(items[0].as_ref().unwrap(), &a);
    assert_eq!(items[1].as_ref().unwrap(), &b);
    assert_eq!(items[2].as_ref().unwrap(), &c);
    assert_eq!(items[2].as_ref().unwrap().stop, None);
}

#[test]
fn a_bad_stop_in_one_item_of_a_batch_fails_that_item_in_place() {
    let a = Answer::stopped(stopped(TEXT, Some(CELL)));
    let c = Answer::not_covered().with_fault(Fault::Absent);
    let body = parse(&String::from_utf8(batch_body(&[(404, a), (404, c)])).unwrap());
    let Value::Array(items) = &body else { panic!("an array") };
    // The second item gets a stop though its fault is not one.
    let env = with(items[1].get("envelope").unwrap(), "stop", parse(r#"{"text":"x"}"#));
    let bad = Value::Array(vec![items[0].clone(), with(&items[1], "envelope", env)]);
    let Batch::Items(got) = check_batch(200, &bad.to_jcs(), &Keys::new(), &[request(), request()]).unwrap() else {
        panic!("items")
    };
    assert!(got[0].is_ok());
    assert_eq!(got[1].as_ref().unwrap_err().code(), ErrorCode::Envelope);
}

#[test]
fn the_answer_to_a_scenario_may_be_a_stop() {
    // A what-if read (5.9): the overrides make the formula stop; the answer is the stop, as the cell itself would give it.
    let overrides = parse(
        r#"[{"cell":{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"value":{"type":"number","value":"1.2"}}]"#,
    );
    let r = Request::new(&"a".repeat(64), Some("2024-03-16T09:00:00.000000Z"))
        .unwrap()
        .with_whatif(&overrides, None)
        .unwrap();
    let a = Answer::stopped(stopped(TEXT, Some(CELL)));
    let back = check_answer(404, &a.to_json(), &Keys::new(), &r).unwrap();
    assert_eq!(back, a);
    // And with no stop it does not read back.
    let alone = Answer::not_covered().with_fault(Fault::Stop);
    envelope_error(check_answer(404, &alone.to_json(), &Keys::new(), &r), "fault alone in a scenario");
}

// ---- LeftOut -------------------------------------------------------------------------------------------------------

fn map(pairs: &[(&str, u64)]) -> BTreeMap<String, u64> {
    pairs.iter().map(|(k, n)| (k.to_string(), *n)).collect()
}

#[test]
fn left_out_with_stops_counts_the_reasons_and_holds_the_texts() {
    let l = LeftOut::with_stops(
        map(&[("E_FORMULA_ABSENT", 1), ("E_FORMULA_STOP", 3)]),
        map(&[("The books do not balance", 2), ("The index misses a row", 1)]),
    )
    .unwrap();
    assert_eq!(l.count, 4);
    assert_eq!(l.reasons.get("E_FORMULA_STOP"), Some(&3));
    assert_eq!(l.stops.get("The books do not balance"), Some(&2));
    assert_eq!(l.stops.get("The index misses a row"), Some(&1));
}

#[test]
fn left_out_without_stops_has_none() {
    let l = LeftOut::new(map(&[("E_FORMULA_ABSENT", 2)])).unwrap();
    assert!(l.stops.is_empty());
    let same = LeftOut::with_stops(map(&[("E_FORMULA_ABSENT", 2)]), BTreeMap::new()).unwrap();
    assert_eq!(l, same);
}

#[test]
fn left_out_new_refuses_the_reason_that_needs_its_texts() {
    envelope_error(LeftOut::new(map(&[("E_FORMULA_STOP", 2)])), "the stop reason without texts");
    envelope_error(LeftOut::new(map(&[("E_FORMULA_ABSENT", 1), ("E_FORMULA_STOP", 1)])), "among others");
}

#[test]
fn the_texts_of_the_stops_must_add_up_to_their_reason() {
    envelope_error(
        LeftOut::with_stops(map(&[("E_FORMULA_STOP", 3)]), map(&[("a", 1), ("b", 1)])),
        "a sum of 2 for a reason of 3",
    );
    envelope_error(
        LeftOut::with_stops(map(&[("E_FORMULA_STOP", 3)]), map(&[("a", 2), ("b", 2)])),
        "a sum of 4 for a reason of 3",
    );
    envelope_error(
        LeftOut::with_stops(map(&[("E_FORMULA_ABSENT", 5), ("E_FORMULA_STOP", 1)]), map(&[("a", 5)])),
        "the sum is not the count",
    );
}

#[test]
fn the_reason_without_its_texts_and_the_texts_without_their_reason_are_refused() {
    envelope_error(LeftOut::with_stops(map(&[("E_FORMULA_STOP", 2)]), BTreeMap::new()), "stops missing");
    envelope_error(LeftOut::with_stops(map(&[("E_FORMULA_ABSENT", 2)]), map(&[("a", 2)])), "stops without the reason");
}

#[test]
fn a_text_of_the_stops_is_checked_as_a_stop_text() {
    envelope_error(LeftOut::with_stops(map(&[("E_FORMULA_STOP", 1)]), map(&[("", 1)])), "an empty text");
    envelope_error(LeftOut::with_stops(map(&[("E_FORMULA_STOP", 1)]), map(&[("one\ntwo", 1)])), "a control character");
    envelope_error(LeftOut::with_stops(map(&[("E_FORMULA_STOP", 1)]), map(&[(&"a".repeat(1025), 1)])), "1025 bytes");
    assert!(LeftOut::with_stops(map(&[("E_FORMULA_STOP", 1)]), map(&[(&"é".repeat(512), 1)])).is_ok());
}

#[test]
fn a_text_that_counts_nothing_is_refused() {
    envelope_error(LeftOut::with_stops(map(&[("E_FORMULA_STOP", 2)]), map(&[("a", 2), ("b", 0)])), "a count of 0");
}

fn slice() -> Slice {
    Slice::from_value(&parse(&format!(
        r#"{{"args":{{"line":"*"}},"fn":"bs","fn_hash":"{}","ns":"rates.example.org"}}"#,
        "a".repeat(64)
    )))
    .unwrap()
}

fn page_with(l: Option<LeftOut>) -> Answer {
    let p = SlicePage::new(slice(), vec![], Some(NEXT.into()));
    Answer::page(match l {
        Some(l) => p.with_left_out(l),
        None => p,
    })
}

fn check_page(v: &Value) -> Result<Answer, datumesh_core::Error> {
    let r = SliceRequest::new(slice().id(), None).unwrap();
    check_slice_answer(200, &v.to_jcs(), &Keys::new(), &r)
}

fn raw_page(left_out: &str) -> Result<Answer, datumesh_core::Error> {
    let body = with(
        &parse(&String::from_utf8(page_with(None).to_json()).unwrap()),
        "left_out",
        Value::String("@@RAW@@".into()),
    );
    let bytes = String::from_utf8(body.to_jcs()).unwrap().replace("\"@@RAW@@\"", left_out);
    check_slice_answer(200, bytes.as_bytes(), &Keys::new(), &SliceRequest::new(slice().id(), None).unwrap())
}

#[test]
fn a_page_with_stops_is_written_back_as_it_was_read() {
    let l = LeftOut::with_stops(
        map(&[("E_FORMULA_ABSENT", 1), ("E_FORMULA_STOP", 3)]),
        map(&[("The books do not balance", 2), ("The index misses a row", 1)]),
    )
    .unwrap();
    let a = page_with(Some(l.clone()));
    let json_text = String::from_utf8(a.to_json()).unwrap();
    assert!(
        json_text.contains(
            r#""left_out":{"count":4,"reasons":{"E_FORMULA_ABSENT":1,"E_FORMULA_STOP":3},"stops":{"The books do not balance":2,"The index misses a row":1}}"#
        ),
        "{json_text}"
    );
    let back = check_page(&parse(&json_text)).unwrap();
    assert_eq!(back.page.as_ref().unwrap().left_out, Some(l));
    assert_eq!(back.to_json(), a.to_json());
}

#[test]
fn stops_are_written_only_when_there_are_some() {
    let a = page_with(Some(LeftOut::new(map(&[("E_FORMULA_ABSENT", 2)])).unwrap()));
    let json_text = String::from_utf8(a.to_json()).unwrap();
    assert!(json_text.contains(r#""left_out":{"count":2,"reasons":{"E_FORMULA_ABSENT":2}}"#), "{json_text}");
    assert!(!json_text.contains("stops"));
}

#[test]
fn a_page_whose_stops_are_malformed_is_refused() {
    let ok = r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{"a":2,"b":1}}"#;
    raw_page(ok).unwrap_or_else(|e| panic!("{e}"));
    let refused = |text: &str, why: &str| envelope_error(raw_page(text), why);
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3}}"#, "the reason without stops");
    refused(r#"{"count":2,"reasons":{"E_FORMULA_ABSENT":2},"stops":{"a":2}}"#, "stops without the reason");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{"a":2}}"#, "a sum of 2");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{"a":2,"b":2}}"#, "a sum of 4");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{"a":3,"b":0}}"#, "a text with 0");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{"":3}}"#, "an empty text");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{"one\ntwo":3}}"#, "a control character");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{"a":"3"}}"#, "a count that is a string");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{"a":3.5}}"#, "a count that is not an integer");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":["a"]}"#, "an array");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{}}"#, "no texts");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":null}"#, "null");
    refused(r#"{"count":3,"reasons":{"E_FORMULA_STOP":3},"stops":{"a":3},"total":1}"#, "another member");
}

#[test]
fn the_texts_in_a_page_are_checked_to_the_byte() {
    let long = "é".repeat(512);
    let over = format!("{long}x");
    raw_page(&format!(r#"{{"count":1,"reasons":{{"E_FORMULA_STOP":1}},"stops":{{"{long}":1}}}}"#))
        .unwrap_or_else(|e| panic!("{e}"));
    envelope_error(
        raw_page(&format!(r#"{{"count":1,"reasons":{{"E_FORMULA_STOP":1}},"stops":{{"{over}":1}}}}"#)),
        "1025 bytes",
    );
}

// ---- Fault ---------------------------------------------------------------------------------------------------------

#[test]
fn the_list_of_faults_is_as_it_was() {
    assert_eq!(Fault::ALL.len(), 9);
    assert!(Fault::ALL.iter().all(|f| f.as_str() != "E_FORMULA_STOP"));
    assert!(!Fault::ALL.contains(&Fault::Stop));
    assert_eq!(Fault::ALL.last(), Some(&Fault::WhatifNoSolution));
    assert_eq!(Fault::PYTHON.len(), 4);
}

#[test]
fn the_new_fault_is_provisional_and_found_by_its_code() {
    assert_eq!(Fault::PROVISIONAL, &[Fault::Stop]);
    assert_eq!(Fault::Stop.as_str(), "E_FORMULA_STOP");
    assert_eq!(Fault::Stop.to_string(), "E_FORMULA_STOP");
    assert_eq!(Fault::from_code("E_FORMULA_STOP"), Some(Fault::Stop));
    for f in Fault::ALL.iter().chain(Fault::PYTHON) {
        assert_eq!(Fault::from_code(f.as_str()), Some(*f), "{f}");
    }
    assert_eq!(Fault::from_code("E_FORMULA_STOPPED"), None);
    assert_eq!(Fault::from_code("e_formula_stop"), None);
}

#[test]
fn the_code_of_a_stop_is_a_fault_and_not_an_error_code() {
    assert_eq!(ErrorCode::from_code("E_FORMULA_STOP"), None);
    assert!(ErrorCode::ALL.iter().all(|c| c.as_str() != "E_FORMULA_STOP"));
}
