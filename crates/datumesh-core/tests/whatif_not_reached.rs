//! SPEC 5.9, "Lists the overrides do not reach" (provisional): the form of an item's `not_reached` in the answer to a
//! `whatif` request of several cells, through the public API only ([`check_whatif_cells`], [`check_batch`]).
//!
//! The bodies are the two valid vectors `whatif-cells/layer-not-reached` and `layer-not-reached-two`, read from the spec
//! submodule, with the `not_reached` of one item replaced (or removed). Every case here was also run through the reference
//! (`tools/canon.py`, `check_whatif_cells`, with `_check_not_reached` as corrected for one cell in `not_added` and
//! `not_removed`): the accepted ones are accepted and every refusal is `E_ENVELOPE`. The vectors of the branch cover the
//! empty array, the two orders, a missing array, both arrays empty, an unknown member, `not_reached` beside no scenario and
//! a slice marker in a cell (`not-reached-open-cell`); these tests cover the rest. A bad `not_reached` refuses the whole
//! answer, not only its item.

mod common;

use common::{keys, spec, str_of};
use datumesh_core::json::{self, Value};
use datumesh_core::{check_batch, check_whatif_cells, Batch, Keys, Request, Result};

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

/// The vector's answer as items; the member `not_reached` of item `at` set to the JSON text `nr` (`None`: removed).
fn items_with(v: &Value, at: usize, nr: Option<&str>) -> Vec<Value> {
    let Value::Array(mut items) = json::parse(str_of(v, "input").as_bytes()).unwrap() else { panic!("an array") };
    let Value::Object(members) = &mut items[at] else { panic!("an item") };
    members.retain(|(k, _)| k != "not_reached");
    if let Some(nr) = nr {
        members.push(("not_reached".into(), json::parse(nr.as_bytes()).unwrap()));
    }
    items
}

fn run_items(v: &Value, items: Vec<Value>) -> Result<Batch> {
    let asked = asked(v);
    let cells: Vec<(&str, Request)> = asked.iter().map(|(t, r)| (t.as_str(), r.clone())).collect();
    check_whatif_cells(200, &Value::Array(items).to_jcs(), &keys(v), &cells).expect("a valid request description")
}

/// The answer of vector `name` with `not_reached` of item `at` set to `nr`.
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
            0,
            Some(
                r##"[{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","lo":"2024-03-01","hi":"2024-03-31"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}]"##,
            ),
        ),
        "a_ranged_argument_in_not_added",
    );
}

#[test]
fn not_reached_null() {
    envelope_error(run("layer-not-reached-two", 0, Some(r##"null"##)), "not_reached_null");
}

#[test]
fn not_reached_an_object() {
    envelope_error(
        run(
            "layer-not-reached-two",
            0,
            Some(
                r##"{"list":{"args":{"base":{"type":"string","value":"EUR"},"date":"*","quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"},"not_added":[{"args":{"base":{"type":"string","value":"EUR"},"date":{"type":"date","value":"2024-03-15"},"quote":{"type":"string","value":"USD"}},"fn":"fx_rate","fn_hash":"7b58ecb8fd23b644c87951d0bd609790ff547cbb23fed27186c669ce2ce0aa80","ns":"rates.example.org"}],"not_removed":[]}"##,
            ),
        ),
        "not_reached_an_object",
    );
}

#[test]
fn not_reached_an_empty_object() {
    envelope_error(run("layer-not-reached-two", 0, Some(r##"{}"##)), "not_reached_an_empty_object");
}

#[test]
fn not_reached_a_string() {
    envelope_error(run("layer-not-reached-two", 0, Some(r##""list""##)), "not_reached_a_string");
}

#[test]
fn not_reached_a_number() {
    envelope_error(run("layer-not-reached-two", 0, Some(r##"1"##)), "not_reached_a_number");
}

#[test]
fn not_reached_a_list_item_that_is_a_string() {
    envelope_error(run("layer-not-reached-two", 0, Some(r##"["list"]"##)), "not_reached_a_list_item_that_is_a_string");
}

#[test]
fn a_bad_fn_hash_in_a_not_added_cell() {
    envelope_error(
        run(
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
            "layer-not-reached-two",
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
    let v = vector("layer-not-reached-two");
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
    for name in ["layer-not-reached", "layer-not-reached-two"] {
        let v = vector(name);
        let items = match json::parse(str_of(&v, "input").as_bytes()).unwrap() {
            Value::Array(items) => items,
            _ => panic!("an array"),
        };
        two_scenarios(run_items(&v, items), name);
    }
}

/// The member changes nothing a client reads: the items with and without `not_reached` give the same [`Batch`], for both
/// valid vectors, and with it taken off one item at a time.
#[test]
fn items_without_not_reached_give_the_same_batch() {
    for name in ["layer-not-reached", "layer-not-reached-two"] {
        let v = vector(name);
        let with = {
            let items = match json::parse(str_of(&v, "input").as_bytes()).unwrap() {
                Value::Array(items) => items,
                _ => panic!("an array"),
            };
            run_items(&v, items).unwrap()
        };
        let mut items = items_with(&v, 0, None);
        items[1] = items_with(&v, 1, None).remove(1);
        let without = run_items(&v, items).unwrap();
        assert_eq!(with, without, "{name}");
        let first_only = run_items(&v, items_with(&v, 0, None)).unwrap();
        assert_eq!(with, first_only, "{name}: item 0 alone without it");
    }
}

/// `not_reached` is of the answer to `cells`: beside an item of a plain batch (5.7), whose item is exactly
/// `{envelope, status}`, it stays refused, and the same batch without it is accepted.
#[test]
fn not_reached_beside_an_item_of_a_plain_batch_is_refused() {
    let v = vector("layer-not-reached-two");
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
    envelope_error(check_batch(200, &plain(true), &k, &reqs), "not_reached in a plain batch");
}
