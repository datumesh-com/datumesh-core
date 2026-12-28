//! The rows by value (provisional; SPEC 4.4 the value slice, 8.2, 10.1 step 7.5, 15.13 "The rows whose value is this"),
//! through the public API only.
//!
//! * the vectors of the read that a verifier library runs (8 `slice`, 4 `receipt`, 15 `entitlement`): they are there, and
//!   the slices and manifests read, write back and hash as they say (`conformance.rs` runs all of them);
//! * `Slice::by_value(cells, value)`: the same slice as the one read from JSON, what it refuses, `Slice::value_part`;
//! * `Slice::contains` for it: the cell slice contains the receipt AND the receipt's value is that value, the type included;
//! * `Manifest` over it, and a computed receipt that rests on one (feature `sign`): a member whose value is the same text in
//!   another type, or another value, is `E_SLICE_MEMBER`; an empty list verifies.
//!
//! Written from BRIEF-where.md and the text of the specification (branch `where`), not from the source.

mod common;

use common::{is_valid, str_of, vectors};
use datumesh_core::json::{self, Value};
use datumesh_core::{Cell, ErrorCode, Manifest, Scalar, Slice, Type};

const NS: &str = "rows.example.org";
const D1: &str = "2026-03-01";

fn where_vectors(group: &str, prefix: &str) -> Vec<Value> {
    vectors(group).into_iter().filter(|v| str_of(v, "id").starts_with(prefix)).collect()
}

fn sc(t: Type, s: &str) -> Scalar {
    Scalar::from_lexical(t, s).unwrap()
}

/// `date(id: <arg>)` of function hash `h`, as slice text; `arg` is JSON.
fn cells_text(h: &str, arg: &str) -> String {
    format!(r#"{{"args":{{"id":{arg}}},"fn":"date","fn_hash":"{h}","ns":"{NS}"}}"#)
}

fn cells(h: &str, arg: &str) -> Slice {
    Slice::from_json(cells_text(h, arg).as_bytes()).unwrap()
}

fn hash() -> String {
    "ab".repeat(32)
}

fn value_text(cells: &str, t: &str, v: &str) -> String {
    format!(r#"{{"cell":{cells},"value":{{"type":"{t}","value":{v}}}}}"#)
}

// ---- the vectors ---------------------------------------------------------------------------------------------------

#[test]
fn the_vectors_a_verifier_runs_are_in_the_submodule() {
    assert_eq!(where_vectors("slice", "slice/where-").len(), 3);
    assert_eq!(where_vectors("invalid", "invalid/slice-where-").len(), 5);
    assert_eq!(where_vectors("receipt", "receipt/where-").len(), 2);
    assert_eq!(where_vectors("invalid", "invalid/receipt-where-").len(), 2);
    assert_eq!(where_vectors("entitlement", "entitlement/where-").len(), 15);
}

#[test]
fn the_slice_vectors_read_write_back_and_hash() {
    let mut all = where_vectors("slice", "slice/where-");
    all.extend(where_vectors("invalid", "invalid/slice-where-"));
    for v in &all {
        let (id, input) = (str_of(v, "id"), str_of(v, "input").as_bytes());
        let is_manifest = json::parse(input).unwrap().get("members").is_some();
        let got = if is_manifest {
            Manifest::from_json(input).map(|m| {
                assert_eq!(m.slice().id(), str_of(v, "slice_id"), "{id}");
                assert_eq!(m.members_hash(), str_of(v, "members_hash"), "{id}");
                assert_eq!(m.entry(), str_of(v, "entry"), "{id}");
                assert!(m.slice().value_part().is_some(), "{id}: its slice is a value slice");
                m.canonical()
            })
        } else {
            Slice::from_json(input).map(|s| {
                assert_eq!(s.id(), str_of(v, "slice_id"), "{id}");
                let (cells, value) = s.value_part().unwrap_or_else(|| panic!("{id}: a value slice"));
                // Made from its two parts it is the same slice.
                assert_eq!(Slice::by_value(cells.clone(), value.clone()).unwrap(), s, "{id}");
                s.canonical()
            })
        };
        match (is_valid(v), got) {
            (true, Ok(c)) => {
                assert_eq!(String::from_utf8(c.clone()).unwrap(), str_of(v, "canonical"), "{id}");
                assert_eq!(datumesh_core::sha256_hex(&c), str_of(v, "sha256"), "{id}");
            }
            (false, Err(e)) => assert_eq!(e.code_str(), str_of(v, "error"), "{id}"),
            (_, other) => panic!("{id}: {other:?}"),
        }
    }
}

// ---- the value slice -----------------------------------------------------------------------------------------------

#[test]
fn by_value_is_the_slice_the_text_describes() {
    let c = cells(&hash(), r#""*""#);
    let s = Slice::by_value(c.clone(), sc(Type::Date, D1)).unwrap();
    // Canonical: `cell` then `value`, exactly those two members.
    let want = value_text(&cells_text(&hash(), r#""*""#), "date", r#""2026-03-01""#);
    assert_eq!(String::from_utf8(s.canonical()).unwrap(), want);
    assert_eq!(s.id(), datumesh_core::sha256_hex(want.as_bytes()));
    assert_ne!(s.id(), c.id(), "a value slice is another slice than its cells'");
    assert_eq!(Slice::from_json(want.as_bytes()).unwrap(), s);
    assert_eq!(Slice::from_value(&s.to_value()).unwrap(), s);
    assert_eq!(datumesh_core::canonicalize_slice(want.as_bytes()).unwrap(), s.canonical());
    assert_eq!(s.value_part(), Some((&c, &sc(Type::Date, D1))));
    assert_eq!(s.fn_hash(), hash());
    assert_eq!(s.function_name(), c.function_name(), "the function of its cells");
    assert!(!s.is_version_slice());
}

#[test]
fn every_type_but_a_blob_can_be_the_value() {
    let c = cells(&hash(), r#"{"hi":"b","lo":"a","type":"string"}"#);
    let all = [
        sc(Type::Date, D1),
        sc(Type::Number, "-1.5"),
        sc(Type::String, ""),
        sc(Type::String, "\"*\" \\ \u{1F600}"),
        sc(Type::Boolean, "true"),
        sc(Type::Boolean, "false"),
        sc(Type::Instant, "2026-03-01T00:00:00.000001Z"),
        sc(Type::from_name("integer").unwrap(), "7"),
        sc(Type::from_name("year").unwrap(), "2026"),
        sc(Type::from_name("month").unwrap(), "2026-03"),
    ];
    let mut ids = std::collections::BTreeSet::new();
    for v in &all {
        let s = Slice::by_value(c.clone(), v.clone()).unwrap_or_else(|e| panic!("{v:?}: {e}"));
        assert_eq!(s.value_part(), Some((&c, v)), "{v:?}");
        assert_eq!(Slice::from_json(&s.canonical()).unwrap(), s, "{v:?}");
        ids.insert(s.id().to_string());
    }
    assert_eq!(ids.len(), all.len(), "another value, or another type, is another slice");
    let blob = sc(Type::Blob, &format!("{}:17:text/plain", "a".repeat(64)));
    assert_eq!(Slice::by_value(c, blob).unwrap_err().code(), ErrorCode::CanonType);
}

#[test]
fn the_same_text_in_another_type_is_another_slice() {
    let c = cells(&hash(), r#""*""#);
    let date = Slice::by_value(c.clone(), sc(Type::Date, D1)).unwrap();
    let text = Slice::by_value(c.clone(), sc(Type::String, D1)).unwrap();
    assert_ne!(date.id(), text.id());
    assert_ne!(date, text);
}

#[test]
fn a_value_slice_is_made_of_a_cell_slice_only() {
    let c = cells(&hash(), r#""*""#);
    let of_a_value = Slice::by_value(c, sc(Type::Date, D1)).unwrap();
    assert!(Slice::by_value(of_a_value, sc(Type::Date, D1)).is_err(), "a value slice of a value slice is no shape");
    let versions = Slice::from_json(
        format!(
            r#"{{"cell":{},"from":"2026-01-01T00:00:00.000000Z","to":"2026-02-01T00:00:00.000000Z"}}"#,
            cells_text(&hash(), r#"{"type":"string","value":"a"}"#)
        )
        .as_bytes(),
    )
    .unwrap();
    assert!(versions.is_version_slice());
    assert!(Slice::by_value(versions, sc(Type::Date, D1)).is_err(), "nor of a version slice");
}

#[test]
fn the_other_kinds_have_no_value_part() {
    assert_eq!(cells(&hash(), r#""*""#).value_part(), None);
    assert_eq!(cells(&hash(), r#"{"hi":"b","lo":"a","type":"string"}"#).value_part(), None);
    let versions = format!(
        r#"{{"cell":{},"from":"2026-01-01T00:00:00.000000Z","to":"2026-02-01T00:00:00.000000Z"}}"#,
        cells_text(&hash(), r#"{"type":"string","value":"a"}"#)
    );
    assert_eq!(Slice::from_json(versions.as_bytes()).unwrap().value_part(), None);
    // An argument named `value` or `cell` makes no value slice of a cell object.
    let odd = format!(r#"{{"args":{{"cell":"*","value":"*"}},"fn":"date","fn_hash":"{}","ns":"{NS}"}}"#, hash());
    assert_eq!(Slice::from_json(odd.as_bytes()).unwrap().value_part(), None);
}

/// The order of the checks (4.4): structure over the whole object, then the cell, then the value.
#[test]
fn the_shape_and_the_order_of_the_checks() {
    let open = cells_text(&hash(), r#""*""#);
    let bound = cells_text(&hash(), r#"{"type":"string","value":"a"}"#);
    let code = |t: &str| Slice::from_json(t.as_bytes()).unwrap_err().code();
    // Exactly `cell` and `value`: without the value it is read as a cell object, which has no `args`.
    assert_eq!(code(&format!(r#"{{"cell":{open}}}"#)), ErrorCode::Schema);
    assert_eq!(code(&format!(r#"{{"value":{{"type":"date","value":"{D1}"}}}}"#)), ErrorCode::Schema);
    assert_eq!(code(&format!(r#"{{"cell":{open},"value":"*"}}"#)), ErrorCode::Schema);
    // A range is no value: there are no ranges of values.
    assert_eq!(
        code(&format!(r#"{{"cell":{open},"value":{{"hi":"2026-03-02","lo":"{D1}","type":"date"}}}}"#)),
        ErrorCode::Schema
    );
    // Structure before canonical form: a value without its text, beside a cell with no open argument.
    assert_eq!(code(&format!(r#"{{"cell":{bound},"value":{{"type":"date"}}}}"#)), ErrorCode::Schema);
    // The cell before the value: no open argument and no such date.
    assert_eq!(code(&value_text(&bound, "date", r#""2026-02-30""#)), ErrorCode::Slice);
    assert_eq!(code(&value_text(&open, "date", r#""2026-02-30""#)), ErrorCode::CanonDate);
    assert_eq!(code(&value_text(&open, "number", r#""1.0""#)), ErrorCode::CanonNumber);
    let blob = format!(r#""{}:17:text/plain""#, "a".repeat(64));
    assert_eq!(code(&value_text(&open, "blob", &blob)), ErrorCode::CanonType);
}

#[test]
fn a_cell_uri_has_no_value_slice() {
    // A cell object is not one of them (4.4): the shape is a slice object's alone.
    let t = value_text(&cells_text(&hash(), r#""*""#), "date", r#""2026-03-01""#);
    assert!(Cell::from_json(t.as_bytes()).is_err());
}

#[test]
fn a_manifest_over_it() {
    let s = Slice::by_value(cells(&hash(), r#""*""#), sc(Type::Date, D1)).unwrap();
    let whole = cells(&hash(), r#""*""#);
    let (a, b) = ("a".repeat(64), "b".repeat(64));
    let m = Manifest::new(s.clone(), vec![a.clone(), b.clone()]).unwrap();
    assert_eq!(m.entry(), format!("slice:{}:{}", s.id(), m.members_hash()));
    assert_eq!(Manifest::from_json(&m.canonical()).unwrap(), m);
    // The same members under the whole list: another entry, so one is never taken for the other.
    let w = Manifest::new(whole, vec![a, b]).unwrap();
    assert_eq!(w.members_hash(), m.members_hash());
    assert_ne!(w.entry(), m.entry());
    // An empty day: the members hash is over `[]`, and two empty days are two entries.
    let e1 = Manifest::new(s, vec![]).unwrap();
    let e2 = Manifest::new(Slice::by_value(cells(&hash(), r#""*""#), sc(Type::Date, "2026-03-02")).unwrap(), vec![])
        .unwrap();
    assert_eq!(e1.members_hash(), datumesh_core::sha256_hex(b"[]"));
    assert_ne!(e1.entry(), e2.entry());
}

// ---- members, and a receipt that rests on them ---------------------------------------------------------------------

#[cfg(feature = "sign")]
mod signed {
    use super::*;
    use datumesh_core::{
        verify, Arg, Args, FunctionDescriptor, Keys, Level, MapResolver, Receipt, ReceiptBuilder, SigningKey,
        VerifyResult,
    };

    const T1: &str = "2026-02-01T00:00:00.000000Z";
    const T2: &str = "2026-02-02T00:00:00.000000Z";

    fn key() -> SigningKey {
        SigningKey::from_seed(&[0x21; 32])
    }

    fn all_keys() -> Keys {
        let k = key();
        let public: String = k.public_key().iter().map(|b| format!("{b:02x}")).collect();
        let doc = format!(
            r#"{{"host":"{NS}","keys":[{{"alg":"ed25519","id":"{}","public":"{public}","valid_from":"2000-01-01T00:00:00.000000Z"}}],"proto":"datumesh/1"}}"#,
            k.key_id()
        );
        let mut keys = Keys::new();
        keys.insert_response(NS, 200, Some(doc.as_bytes()));
        keys
    }

    fn receipt_json(r: &Receipt) -> Vec<u8> {
        let mut members = vec![("sig".to_string(), Value::String(r.sig().to_string()))];
        members.extend(json::parse(r.payload()).unwrap().as_object().unwrap().iter().cloned());
        Value::Object(members).to_jcs()
    }

    fn cell(name: &str, h: &str, arg: &str, v: Scalar) -> Cell {
        let args: Args = [(arg.to_string(), Arg::Value(v))].into_iter().collect();
        Cell { ns: NS.into(), fn_name: name.into(), fn_hash: h.into(), args }
    }

    fn receipt(c: Cell, v: Scalar, tx: &str, inputs: Vec<String>) -> Receipt {
        ReceiptBuilder::new()
            .cell(c)
            .value(v)
            .valid(Args::new())
            .asof(tx)
            .tx(tx)
            .issued(tx)
            .publisher(NS)
            .signer_host(NS)
            .inputs(inputs)
            .licence("CC0-1.0")
            .summary("A test value.")
            .sign(&key())
            .unwrap()
    }

    fn date_of(id: &str, v: Scalar) -> Receipt {
        receipt(cell("date", &hash(), "id", sc(Type::String, id)), v, T1, vec![])
    }

    #[test]
    fn contains_asks_the_cell_and_the_value() {
        let s = Slice::by_value(cells(&hash(), r#""*""#), sc(Type::Date, D1)).unwrap();
        assert!(s.contains(&date_of("a", sc(Type::Date, D1))));
        assert!(!s.contains(&date_of("a", sc(Type::Date, "2026-03-02"))), "a row of another day");
        assert!(!s.contains(&date_of("a", sc(Type::String, D1))), "the same text in another type is not the value");
        let of = |c: Cell| receipt(c, sc(Type::Date, D1), T1, vec![]);
        let id = || sc(Type::String, "a");
        assert!(!s.contains(&of(cell("date", &"cd".repeat(32), "id", id()))), "another function hash");
        assert!(!s.contains(&of(cell("due", &hash(), "id", id()))), "another function name");
        assert!(!s.contains(&of(cell("date", &hash(), "row", id()))), "another argument");
        let ranged =
            Slice::by_value(cells(&hash(), r#"{"hi":"b","lo":"a","type":"string"}"#), sc(Type::Date, D1)).unwrap();
        assert!(
            ranged.contains(&date_of("a", sc(Type::Date, D1))) && ranged.contains(&date_of("b", sc(Type::Date, D1)))
        );
        assert!(!ranged.contains(&date_of("c", sc(Type::Date, D1))), "outside the range, with the value");
        assert!(!ranged.contains(&date_of("a", sc(Type::Date, "2026-03-02"))), "inside it, without the value");
        // Its cells' slice contains them whatever the value.
        assert!(s.value_part().unwrap().0.contains(&date_of("a", sc(Type::Date, "2026-03-02"))));
        // A truth value is not the text that reads the same.
        let yes = Slice::by_value(cells(&hash(), r#""*""#), sc(Type::Boolean, "true")).unwrap();
        assert!(yes.contains(&date_of("a", sc(Type::Boolean, "true"))));
        assert!(!yes.contains(&date_of("a", sc(Type::String, "true"))));
        assert!(!yes.contains(&date_of("a", sc(Type::Boolean, "false"))));
    }

    /// A receipt of ids(d) = how many rows of `date` are dated `d`, resting on the value slice of D1 with these members.
    fn count_over(members: &[Receipt]) -> VerifyResult {
        let descriptor = FunctionDescriptor::from_json(
            format!(
                r#"{{"code":{{"body":"ids","lang":"native_test"}},"inputs":["{NS}/date"],"signature":{{"args":{{"d":{{"type":"date","valid":false}}}},"returns":{{"type":"number","unit":"1"}}}}}}"#
            )
            .as_bytes(),
        )
        .unwrap();
        let s = Slice::by_value(cells(&hash(), r#""*""#), sc(Type::Date, D1)).unwrap();
        let mut hashes: Vec<String> = members.iter().map(|m| m.hash().to_string()).collect();
        hashes.sort();
        let m = Manifest::new(s, hashes).unwrap();
        let value = sc(Type::Number, &members.len().to_string());
        let c = cell("ids", &descriptor.hash(), "d", sc(Type::Date, D1));
        let r = receipt(c.clone(), value.clone(), T2, vec![m.entry()]);
        let mut with = MapResolver::new();
        with.insert_descriptor(descriptor.hash(), descriptor.canonical());
        for x in members {
            with.insert_receipt(x.hash(), receipt_json(x));
        }
        with.insert_manifest(m.entry(), m.canonical());
        with.insert_value(c.id(), value);
        with.insert_lineage(c.id(), vec![m.entry()]);
        verify(&receipt_json(&r), &all_keys(), Some(&with), None)
    }

    #[test]
    fn a_receipt_over_rows_that_state_the_value_recomputes() {
        let r = count_over(&[date_of("a", sc(Type::Date, D1)), date_of("b", sc(Type::Date, D1))]);
        assert!(r.ok, "{r:?}");
        assert_eq!(r.level, Some(Level::Recomputed), "{r:?}");
        let empty = count_over(&[]);
        assert_eq!(empty.level, Some(Level::Recomputed), "a day no row is on: {empty:?}");
    }

    #[test]
    fn a_member_that_does_not_state_the_value_is_no_member() {
        for (what, v) in
            [("another day", sc(Type::Date, "2026-03-02")), ("the same text in another type", sc(Type::String, D1))]
        {
            let r = count_over(&[date_of("a", sc(Type::Date, D1)), date_of("b", v)]);
            assert!(!r.ok, "{what}: {r:?}");
            assert_eq!(r.error().unwrap().code(), ErrorCode::SliceMember, "{what}: {r:?}");
        }
    }
}
