//! SPEC 5.9, "Lists the overrides do not reach" (provisional): the form of an item's `lists_missed` in the answer to a
//! `whatif` request of several cells, through the public API only ([`check_whatif_cells`], [`check_batch`]).
//!
//! The bodies are the two valid vectors `whatif-cells/layer-lists-missed` and `layer-lists-missed-two`, read from the spec
//! submodule, with the `lists_missed` of one item replaced (or removed). Every case here was also run through the reference
//! (`tools/canon.py`, `check_whatif_cells`, with `_check_not_reached` as corrected for one cell in `not_added` and
//! `not_removed`): the accepted ones are accepted and every refusal is `E_ENVELOPE`. The vectors of the branch cover the
//! empty array, the two orders, a missing array, both arrays empty, an unknown member, `lists_missed` beside no scenario and
//! a slice marker in a cell (`layer-whatif-cells-lists-missed-open-cell`); these tests cover the rest. A bad `lists_missed` refuses the whole
//! answer, not only its item.

mod common;

use common::{keys, spec, str_of};
use datumesh_core::json::{self, Value};
use datumesh_core::{
    check_answer, check_batch, check_whatif_cells, Answer, Batch, Cell, ErrorCode, Keys, Request, Result, Slice,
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

/// The vector's answer as items; the member `lists_missed` of item `at` set to the JSON text `nr` (`None`: removed).
fn items_with(v: &Value, at: usize, nr: Option<&str>) -> Vec<Value> {
    let Value::Array(mut items) = json::parse(str_of(v, "input").as_bytes()).unwrap() else { panic!("an array") };
    let Value::Object(members) = &mut items[at] else { panic!("an item") };
    members.retain(|(k, _)| k != "lists_missed");
    if let Some(nr) = nr {
        members.push(("lists_missed".into(), json::parse(nr.as_bytes()).unwrap()));
    }
    items
}

fn run_items(v: &Value, items: Vec<Value>) -> Result<Batch> {
    let asked = asked(v);
    let cells: Vec<(&str, Request)> = asked.iter().map(|(t, r)| (t.as_str(), r.clone())).collect();
    check_whatif_cells(200, &Value::Array(items).to_jcs(), &keys(v), &cells).expect("a valid request description")
}

/// The answer of vector `name` with `lists_missed` of item `at` set to `nr`.
fn run(name: &str, at: usize, nr: Option<&str>) -> Result<Batch> {
    let v = vector(name);
    run_items(&v, items_with(&v, at, nr))
}

fn envelope_error(r: Result<Batch>, what: &str) {
    match r {
        Err(e) => assert_eq!(e.code_str(), "E_ENVELOPE", "{what}: {e}"),
        Ok(b) => panic!("{what}: the whole answer is refused, got {b:?}"),
    }
}

fn two_scenarios(r: Result<Batch>, what: &str) {
    match r {
        Ok(Batch::Items(items)) => {
            assert_eq!(items.len(), 2, "{what}");
            assert!(items.iter().all(|i| i.is_ok()), "{what}: {items:?}");
        }
        other => panic!("{what}: {other:?}"),
    }
}

#[test]
fn a_single_list_accepted() {
    two_scenarios(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "a_single_list_accepted",
    );
}

#[test]
fn a_ranged_list_accepted() {
    two_scenarios(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","lo":"2024-03-01","hi":"2024-03-31"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "a_ranged_list_accepted",
    );
}

#[test]
fn a_list_only_not_removed_accepted() {
    two_scenarios(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[],"not_removed":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}]}]"##,
            ),
        ),
        "a_list_only_not_removed_accepted",
    );
}

#[test]
fn the_same_list_twice() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]},{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "the_same_list_twice",
    );
}

#[test]
fn the_same_list_twice_with_other_cells() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]},{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[],"not_removed":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"GBP"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}]}]"##,
            ),
        ),
        "the_same_list_twice_with_other_cells",
    );
}

#[test]
fn the_same_cell_twice_in_not_added() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "the_same_cell_twice_in_not_added",
    );
}

#[test]
fn the_same_cell_twice_in_not_removed() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[],"not_removed":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}]}]"##,
            ),
        ),
        "the_same_cell_twice_in_not_removed",
    );
}

#[test]
fn a_version_slice_as_list() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"cell":{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"from":"2024-01-01T00:00:00.000000Z","to":"2024-06-01T00:00:00.000000Z"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "a_version_slice_as_list",
    );
}

#[test]
fn a_plain_cell_as_list() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "a_plain_cell_as_list",
    );
}

#[test]
fn an_open_argument_in_not_added() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "an_open_argument_in_not_added",
    );
}

#[test]
fn an_open_argument_in_not_removed() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[],"not_removed":[{"args":{"base":"*","date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}]}]"##,
            ),
        ),
        "an_open_argument_in_not_removed",
    );
}

#[test]
fn a_ranged_argument_in_not_added() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","lo":"2024-03-01","hi":"2024-03-31"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "a_ranged_argument_in_not_added",
    );
}

#[test]
fn lists_missed_null() {
    envelope_error(run("layer-lists-missed-two", 0, Some(r##"null"##)), "lists_missed_null");
}

#[test]
fn lists_missed_an_object() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}"##,
            ),
        ),
        "lists_missed_an_object",
    );
}

#[test]
fn lists_missed_an_empty_object() {
    envelope_error(run("layer-lists-missed-two", 0, Some(r##"{}"##)), "lists_missed_an_empty_object");
}

#[test]
fn lists_missed_a_string() {
    envelope_error(run("layer-lists-missed-two", 0, Some(r##""list""##)), "lists_missed_a_string");
}

#[test]
fn lists_missed_a_number() {
    envelope_error(run("layer-lists-missed-two", 0, Some(r##"1"##)), "lists_missed_a_number");
}

#[test]
fn lists_missed_a_list_item_that_is_a_string() {
    envelope_error(
        run("layer-lists-missed-two", 0, Some(r##"["list"]"##)),
        "lists_missed_a_list_item_that_is_a_string",
    );
}

#[test]
fn a_bad_fn_hash_in_a_not_added_cell() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa8","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "a_bad_fn_hash_in_a_not_added_cell",
    );
}

#[test]
fn an_upper_case_fn_hash_in_a_not_removed_cell() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[],"not_removed":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7B58ECB8FD23B644C87951D0BD609790FF547CBB23FED27186C669CE2CE0AA80","ns":"rates.example.org"}]}]"##,
            ),
        ),
        "an_upper_case_fn_hash_in_a_not_removed_cell",
    );
}

#[test]
fn a_bad_fn_hash_in_the_list() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"zz58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "a_bad_fn_hash_in_the_list",
    );
}

#[test]
fn a_bad_list_on_the_second_item_refuses_the_whole() {
    envelope_error(
        run(
            "layer-lists-missed-two",
            1,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[],"not_removed":[]}]"##,
            ),
        ),
        "a_bad_list_on_the_second_item_refuses_the_whole",
    );
}

/// Item 0 names a good list and item 1 a bad one: the whole answer is `E_ENVELOPE`, not an item's error in its place.
#[test]
fn a_good_list_on_item_0_and_a_bad_one_on_item_1() {
    let v = vector("layer-lists-missed-two");
    let mut items = items_with(
        &v,
        0,
        Some(
            r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
        ),
    );
    items[1] = items_with(&v, 1, Some("[]")).remove(1);
    envelope_error(run_items(&v, items), "an empty array on item 1");
}

/// The unchanged vectors are accepted (the control of the cases above).
#[test]
fn the_unchanged_vectors_are_accepted() {
    for name in ["layer-lists-missed", "layer-lists-missed-two"] {
        let v = vector(name);
        let items = match json::parse(str_of(&v, "input").as_bytes()).unwrap() {
            Value::Array(items) => items,
            _ => panic!("an array"),
        };
        two_scenarios(run_items(&v, items), name);
    }
}

/// The batch with every answer's `lists_missed` taken out, and what it was.
fn apart(b: Batch) -> (Batch, Vec<usize>) {
    match b {
        Batch::Items(mut items) => {
            let sizes = items.iter_mut().flatten().map(|a| std::mem::take(&mut a.lists_missed).len()).collect();
            (Batch::Items(items), sizes)
        }
        other => (other, Vec::new()),
    }
}

/// The member changes nothing else a client reads: the items with and without `lists_missed` give the same answers apart from
/// `lists_missed`, for both valid vectors, and with it taken off one item at a time; without it the member is empty.
#[test]
fn items_without_lists_missed_give_the_same_answers_apart_from_the_lists() {
    for name in ["layer-lists-missed", "layer-lists-missed-two"] {
        let v = vector(name);
        let with = {
            let items = match json::parse(str_of(&v, "input").as_bytes()).unwrap() {
                Value::Array(items) => items,
                _ => panic!("an array"),
            };
            run_items(&v, items).unwrap()
        };
        let (with, handed) = apart(with);
        assert!(handed[0] > 0, "{name}: the vector's item 0 has lists, handed on");
        let mut items = items_with(&v, 0, None);
        items[1] = items_with(&v, 1, None).remove(1);
        let (without, none) = apart(run_items(&v, items).unwrap());
        assert_eq!(with, without, "{name}");
        assert!(none.iter().all(|n| *n == 0), "{name}: empty without the lists: {none:?}");
        let (first_only, none) = apart(run_items(&v, items_with(&v, 0, None)).unwrap());
        assert_eq!(with, first_only, "{name}: item 0 alone without it");
        assert!(none.iter().all(|n| *n == 0), "{name}: empty without the lists: {none:?}");
    }
}

/// `lists_missed` is of the answer to `cells`: beside an item of a plain batch (5.7), whose item is exactly
/// `{envelope, status}`, it stays refused, and the same batch without it is accepted.
#[test]
fn lists_missed_beside_an_item_of_a_plain_batch_is_refused() {
    let v = vector("layer-lists-missed-two");
    let reqs: Vec<Request> = asked(&v).into_iter().map(|(_, r)| r).collect();
    let plain = |with: bool| -> Vec<u8> {
        let mut items = items_with(
            &v,
            0,
            if with {
                Some(
                    r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
                )
            } else {
                None
            },
        );
        items[1] = items_with(&v, 1, None).remove(1);
        for item in &mut items {
            let Value::Object(m) = item else { panic!("an item") };
            m.retain(|(k, _)| k != "request");
        }
        Value::Array(items).to_jcs()
    };
    let k: Keys = keys(&v);
    match check_batch(200, &plain(false), &k, &reqs) {
        Ok(Batch::Items(items)) => assert!(items.iter().all(|i| i.is_ok()), "{items:?}"),
        other => panic!("the plain batch: {other:?}"),
    }
    envelope_error(check_batch(200, &plain(true), &k, &reqs), "lists_missed in a plain batch");
}

/// `check_whatif_cells` hands the lists on (`Answer::lists_missed`): in an answer of two cells where the first has two lists
/// missed, the first answer holds them in the order sent (ascending by slice id) with the cells of `not_added` and
/// `not_removed` in order, the second answer's is empty, and `to_json` of the answer does not carry the word (it is no
/// member of the envelope). A plain `check_batch` gives it empty. Without the change `Answer` has no `lists_missed` (the
/// member of the mesh's item was checked and dropped), so this does not compile or the vectors are empty.
#[test]
fn the_lists_are_handed_on_in_the_answer() {
    let v = vector("layer-lists-missed-two");
    let input = json::parse(str_of(&v, "input").as_bytes()).unwrap();
    let Value::Array(sent) = &input else { panic!("an array") };
    let Some(Value::Array(lists)) = sent[0].get("lists_missed") else { panic!("the vector's item 0 has lists_missed") };
    assert_eq!(lists.len(), 2, "the vector has two lists missed");
    let cells_of = |l: &Value, k: &str| -> Vec<String> {
        let Some(Value::Array(cs)) = l.get(k) else { panic!("{k}") };
        cs.iter().map(|c| Cell::from_value(c).unwrap().id()).collect()
    };
    let sizes: Vec<(usize, usize)> =
        lists.iter().map(|l| (cells_of(l, "not_added").len(), cells_of(l, "not_removed").len())).collect();
    assert_eq!(sizes, [(1, 0), (1, 2)], "the shape the vector is written for");

    let items = match run_items(&v, items_with_all(&v)).unwrap() {
        Batch::Items(items) => items,
        other => panic!("{other:?}"),
    };
    assert_eq!(items.len(), 2);
    let first = items[0].as_ref().unwrap();
    assert_eq!(first.lists_missed.len(), 2);
    for (got, sent) in first.lists_missed.iter().zip(lists) {
        assert_eq!(
            got.list.id(),
            Slice::from_value(sent.get("list").unwrap()).unwrap().id(),
            "the list, by its slice id"
        );
        let ids = |cs: &[Cell]| cs.iter().map(|c| c.id()).collect::<Vec<_>>();
        assert_eq!(ids(&got.not_added), cells_of(sent, "not_added"), "not_added, in order");
        assert_eq!(ids(&got.not_removed), cells_of(sent, "not_removed"), "not_removed, in order");
    }
    assert!(first.lists_missed[0].list.id() < first.lists_missed[1].list.id(), "ascending by slice id");
    assert!(items[1].as_ref().unwrap().lists_missed.is_empty(), "the other cell has none");
    for a in &items {
        let text = String::from_utf8(a.as_ref().unwrap().to_json()).unwrap();
        assert!(!text.contains("lists_missed"), "not a member of the envelope: {text}");
    }
}

/// The vector's items as sent, with the member of item 0 as it stands.
fn items_with_all(v: &Value) -> Vec<Value> {
    let Value::Array(items) = json::parse(str_of(v, "input").as_bytes()).unwrap() else { panic!("an array") };
    items
}

/// A plain batch (5.7) has no `lists_missed`: every answer's is empty.
#[test]
fn a_plain_batch_gives_it_empty() {
    let v = vector("layer-lists-missed-two");
    let reqs: Vec<Request> = asked(&v).into_iter().map(|(_, r)| r).collect();
    let mut items = items_with_all(&v);
    for item in &mut items {
        let Value::Object(m) = item else { panic!("an item") };
        m.retain(|(k, _)| k != "request" && k != "lists_missed");
    }
    match check_batch(200, &Value::Array(items).to_jcs(), &keys(&v), &reqs) {
        Ok(Batch::Items(items)) => {
            assert_eq!(items.len(), 2);
            assert!(items.iter().all(|a| a.as_ref().unwrap().lists_missed.is_empty()));
        }
        other => panic!("{other:?}"),
    }
}

// ---- E_SCHEMA: the answer to a whatif request that is malformed, and a request of no cell -----------------------------------

const SCHEMA_REFUSAL: &[u8] = br#"{"error":"E_SCHEMA","outcome":"bad_request"}"#;

fn whatif_requests() -> Vec<(String, Request)> {
    asked(&vector("layer-lists-missed"))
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
    let v = vector("layer-lists-missed");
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
