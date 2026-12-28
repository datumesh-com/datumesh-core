//! The checks beside a figure (provisional; SPEC 5.5 `checks`, 5.6, 5.7, 5.9, 16.1, 16.2, 16.8, 16.10), through the public API
//! only.
//!
//! * the vectors a verifier library runs (12 `envelope`, 28 invalid; 8 `class`, 17 invalid; 1 `describe`, 1 invalid; 1 `batch`;
//!   2 `whatif-cells`): checked, handed on, and written back the same;
//! * `Checks`: the status worked out from the counts, over every combination of zero and not zero; `Checks::add`, by hand and
//!   against what the `elsewhere` vectors of the kind `checks` say;
//! * `checked_by` of a class: read, flattened, and absent for a class without it, whose hash stays.
//!
//! Written from BRIEF-checks.md and the text of the specification (branch `checks`, 8ba3757), not from the source.

mod common;

use std::collections::BTreeMap;

use common::{is_valid, keys, str_of, vectors};
use datumesh_core::json::{self, Value};
use datumesh_core::{
    check_answer, check_batch, check_describe, check_envelope_extras, check_slice_answer, check_whatif_cells,
    define_class, Answer, Batch, CheckStatus, Checks, ClassDescriptor, ClassEnv, ErrorCode, FunctionDescriptor, Keys,
    Request, SliceRequest,
};

// ---- the provisional names the contract does not give, one place each ----------------------------------------------------

/// The request asked for the checks (5.5, the request description's `checks`).
fn asked(r: Request) -> Request {
    r.with_checks()
}

fn asked_slice(r: SliceRequest) -> SliceRequest {
    r.with_checks()
}

fn add(to: &mut Checks, other: &Checks) {
    to.add(other);
}

fn word(s: CheckStatus) -> &'static str {
    s.as_str()
}

// ---- helpers ---------------------------------------------------------------------------------------------------------------

/// agreed, explained, not_agreed, not_checked.
fn checks(n: [u64; 4], first: &[&str], unfinished: bool) -> Checks {
    let mut c = Checks::default();
    [c.agreed, c.explained, c.not_agreed, c.not_checked] = n;
    c.first_not_agreed = first.iter().map(|s| s.to_string()).collect();
    c.unfinished = unfinished;
    c
}

/// The member `checks` of a body, read here by hand.
fn said(v: &Value) -> Checks {
    let n = |k: &str| v.get(k).and_then(Value::as_number_text).unwrap().parse().unwrap();
    let first: Vec<&str> = match v.get("first_not_agreed") {
        Some(Value::Array(a)) => a.iter().map(|x| x.as_str().unwrap()).collect(),
        _ => Vec::new(),
    };
    checks([n("agreed"), n("explained"), n("not_agreed"), n("not_checked")], &first, v.get("unfinished").is_some())
}

fn parse(text: &str) -> Value {
    json::parse(text.as_bytes()).unwrap()
}

fn group(dir: &str, prefix: &str) -> Vec<Value> {
    let prefix = format!("{dir}/{prefix}");
    vectors(dir).into_iter().filter(|v| str_of(v, "id").starts_with(&prefix)).collect()
}

fn status(v: &Value) -> u16 {
    v.get("status").and_then(Value::as_number_text).unwrap().parse().unwrap()
}

fn wants_checks(req: &Value) -> bool {
    req.get("checks") == Some(&Value::Bool(true))
}

fn request(req: &Value) -> Request {
    let (id, asof) = (str_of(req, "cell_id"), req.get("asof").and_then(Value::as_str));
    let mut r = match req.get("job").and_then(Value::as_str) {
        Some(job) => Request::with_job(id, asof, job).unwrap(),
        None => Request::new(id, asof).unwrap(),
    };
    if let Some(o) = req.get("overrides") {
        r = r.with_whatif(o, req.get("solve").and_then(Value::as_str)).unwrap();
    }
    if wants_checks(req) {
        asked(r)
    } else {
        r
    }
}

fn slice_request(req: &Value) -> SliceRequest {
    let r = SliceRequest::new(str_of(req, "slice_id"), req.get("asof").and_then(Value::as_str)).unwrap();
    if wants_checks(req) {
        asked_slice(r)
    } else {
        r
    }
}

/// An envelope vector, through the check of its endpoint.
fn answer(v: &Value) -> datumesh_core::Result<Answer> {
    let (req, body) = (v.get("request").unwrap(), str_of(v, "input").as_bytes());
    if req.get("slice_id").is_some() {
        check_slice_answer(status(v), body, &keys(v), &slice_request(req))
    } else {
        check_answer(status(v), body, &keys(v), &request(req))
    }
}

/// An `ok` envelope to a request that asked, with `checks` as this JSON text stands (never written anew: `1e0` stays `1e0`).
fn ok_with(text: &str) -> Result<Answer, ErrorCode> {
    let v = common::vector_by_id("envelope/checks-not-said");
    let body = format!("{{\"checks\":{text},{}", str_of(&v, "input").strip_prefix('{').unwrap());
    check_answer(200, body.as_bytes(), &keys(&v), &request(v.get("request").unwrap())).map_err(|e| e.code())
}

// ---- the vectors -----------------------------------------------------------------------------------------------------------

#[test]
fn the_vectors_a_verifier_runs_are_in_the_submodule() {
    assert_eq!(group("envelope", "checks-").len(), 12);
    assert_eq!(group("invalid", "envelope-checks-").len(), 28);
    assert_eq!(group("class", "checks-").len(), 8);
    assert_eq!(group("invalid", "class-checks-").len(), 17);
    assert_eq!(group("describe", "checks-").len(), 1);
    assert_eq!(group("invalid", "describe-checks-").len(), 1);
    assert_eq!(group("batch", "checks-").len(), 1);
    assert_eq!(group("whatif-cells", "checks-").len(), 2);
}

#[test]
fn the_envelope_vectors_are_checked_handed_on_and_written_back() {
    let mut with = 0;
    for v in group("envelope", "checks-").iter().chain(&group("invalid", "envelope-checks-")) {
        let id = str_of(v, "id");
        let got = answer(v);
        if !is_valid(v) {
            assert_eq!(got.err().unwrap_or_else(|| panic!("{id}: accepted")).code_str(), str_of(v, "error"), "{id}");
            continue;
        }
        let a = got.unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(a.outcome.as_str(), str_of(v, "outcome"), "{id}");
        let body = parse(str_of(v, "input"));
        assert_eq!(a.checks, body.get("checks").map(said), "{id}: handed on, and absent is not no_check");
        if let Some(c) = &a.checks {
            assert_eq!(word(c.status()), str_of(body.get("checks").unwrap(), "status"), "{id}");
            with += 1;
        }
        if let (Some(p), Some(Value::Array(ms))) = (&a.page, body.get("members")) {
            let want: Vec<Option<Checks>> = ms.iter().map(|m| m.get("checks").map(said)).collect();
            assert_eq!(p.members.iter().map(|m| m.checks.clone()).collect::<Vec<_>>(), want, "{id}: each its own");
            assert!(want.iter().any(Option::is_some) && want.iter().any(Option::is_none), "{id}");
        }
        assert_eq!(a.to_json(), body.to_jcs(), "{id}: written back the same");
    }
    assert_eq!(with, 8, "ok, stale, scenario, no-check, job and the three unfinished");
}

#[test]
fn the_extras_of_an_envelope_hand_it_on() {
    let v = common::vector_by_id("envelope/checks-ok");
    let (req, body) = (request(v.get("request").unwrap()), str_of(&v, "input"));
    let (_, extras) = check_envelope_extras(200, body.as_bytes(), &keys(&v), &req).unwrap();
    assert_eq!(extras.checks, Some(said(parse(body).get("checks").unwrap())));
    let v = common::vector_by_id("envelope/checks-not-said");
    let (_, extras) = check_envelope_extras(200, str_of(&v, "input").as_bytes(), &keys(&v), &req).unwrap();
    assert_eq!(extras.checks, None);
}

/// Each item answers its own request (5.7): one that was not asked and says it fails in its place, and only there.
#[test]
fn the_batch_vector_asks_for_each_item_by_itself() {
    let v = &group("batch", "checks-")[0];
    let Some(Value::Array(reqs)) = v.get("requests") else { panic!("requests") };
    let reqs: Vec<Request> = reqs.iter().map(request).collect();
    let Ok(Batch::Items(items)) = check_batch(status(v), str_of(v, "input").as_bytes(), &keys(v), &reqs) else {
        panic!("a batch of three")
    };
    assert_eq!(items.len(), 3);
    assert!(items[0].as_ref().unwrap().checks.is_some());
    assert_eq!(items[1].as_ref().unwrap().checks, None);
    assert_eq!(items[2].as_ref().unwrap_err().code(), ErrorCode::Envelope);
}

#[test]
fn the_vectors_of_several_cells_under_one_set_of_overrides() {
    for v in group("whatif-cells", "checks-") {
        let id = str_of(&v, "id");
        let asof = v.get("asof").and_then(Value::as_str);
        let Some(Value::Array(cells)) = v.get("cells") else { panic!("{id}: cells") };
        let of = |c: &Value| {
            let r = Request::new(str_of(c, "cell_id"), asof).unwrap();
            let r = r.with_whatif(v.get("overrides").unwrap(), None).unwrap();
            if wants_checks(&v) {
                asked(r)
            } else {
                r
            }
        };
        let cells: Vec<(&str, Request)> = cells.iter().map(|c| (str_of(c, "request"), of(c))).collect();
        let got = check_whatif_cells(status(&v), str_of(&v, "input").as_bytes(), &keys(&v), &cells).unwrap();
        let Ok(Batch::Items(items)) = got else { panic!("{id}: a batch") };
        let Value::Array(body) = parse(str_of(&v, "input")) else { panic!("{id}") };
        assert_eq!(items.len(), 2, "{id}");
        for (i, item) in items.iter().enumerate() {
            if wants_checks(&v) {
                let want = said(body[i].get("envelope").unwrap().get("checks").unwrap());
                assert_eq!(item.as_ref().unwrap().checks, Some(want), "{id}: item {i}");
            } else {
                assert_eq!(item.as_ref().unwrap_err().code(), ErrorCode::Envelope, "{id}: item {i}");
            }
        }
    }
}

// ---- the class ------------------------------------------------------------------------------------------------------------

fn env_of(v: &Value) -> ClassEnv {
    let env = v.get("env").unwrap();
    // The definer is the namespace of the class unless the vector says another.
    let host = str_of(v, "name").split('/').next().unwrap();
    let mut out = ClassEnv::new(env.get("definer").and_then(Value::as_str).unwrap_or(host));
    if let Some(Value::Array(a)) = env.get("functions") {
        a.iter().for_each(|f| out.insert_function(FunctionDescriptor::from_value(f).unwrap()));
    }
    if let Some(Value::Array(a)) = env.get("classes") {
        a.iter().for_each(|c| out.insert_class(ClassDescriptor::from_value(c).unwrap()));
    }
    out
}

fn checked_by(v: &Value) -> BTreeMap<String, Vec<String>> {
    let list = |x: &Value| match x {
        Value::Array(a) => a.iter().map(|c| c.as_str().unwrap().to_string()).collect(),
        _ => panic!("a list"),
    };
    v.get("checked_by").and_then(Value::as_object).unwrap_or(&[]).iter().map(|(m, x)| (m.clone(), list(x))).collect()
}

#[test]
fn the_class_vectors_flatten_and_refuse() {
    for v in group("class", "checks-").iter().chain(&group("invalid", "class-checks-")) {
        let id = str_of(v, "id");
        let got = define_class(str_of(v, "name"), str_of(v, "input").as_bytes(), &env_of(v));
        if !is_valid(v) {
            assert_eq!(got.err().unwrap_or_else(|| panic!("{id}: accepted")).code_str(), str_of(v, "error"), "{id}");
            continue;
        }
        let flat = got.unwrap_or_else(|e| panic!("{id}: {e}"));
        assert_eq!(String::from_utf8(flat.canonical()).unwrap(), str_of(v, "flattened"), "{id}");
        assert_eq!(flat.hash(), str_of(v, "class_hash"), "{id}");
        let want = checked_by(&parse(str_of(v, "flattened")));
        assert!(!want.is_empty(), "{id}");
        assert_eq!(flat.checked_by, want, "{id}");
        assert_eq!(ClassDescriptor::from_json(str_of(v, "flattened").as_bytes()).unwrap(), flat, "{id}: read back");
    }
}

/// A class without it keeps its hash: the member is absent, never an empty object. With it, another class hash.
#[test]
fn a_class_without_checks_has_no_such_member() {
    let with = ClassDescriptor::from_json(str_of(&common::vector_by_id("class/checks-one"), "flattened").as_bytes());
    let mut c = with.unwrap();
    let hash = c.hash();
    c.checked_by.clear();
    let text = String::from_utf8(c.canonical()).unwrap();
    assert!(!text.contains("checked_by"), "{text}");
    assert_eq!(ClassDescriptor::from_json(text.as_bytes()).unwrap(), c);
    assert_ne!(c.hash(), hash);
    // Every class vector of before: read and written, the same bytes.
    let older = vectors("class").into_iter().filter(|v| !str_of(v, "id").starts_with("class/checks-"));
    let mut n = 0;
    for v in older.filter(|v| is_valid(v)) {
        let c = ClassDescriptor::from_json(str_of(&v, "flattened").as_bytes()).unwrap();
        assert!(c.checked_by.is_empty(), "{}", str_of(&v, "id"));
        assert_eq!(c.hash(), str_of(&v, "class_hash"), "{}", str_of(&v, "id"));
        n += 1;
    }
    assert!(n >= 10, "{n}");
}

/// 16.1, the order of the checks: the structure over the whole descriptor first, and `checked_by` as the last member.
#[test]
fn the_order_of_the_checks_of_a_class() {
    let v = common::vector_by_id("class/checks-one");
    let input = parse(str_of(&v, "input"));
    let code = |edits: &[(&str, &str)]| {
        let mut d = input.clone();
        for (k, x) in edits {
            d = common::edit(&d, &[*k], Some(parse(x)));
        }
        define_class(str_of(&v, "name"), &d.to_jcs(), &env_of(&v)).unwrap_err().code_str().to_string()
    };
    // A wrong shape in it comes before a wrong order of the keys; a name of no method comes after.
    assert_eq!(code(&[("order", r#"["account","account"]"#), ("checked_by", r#"{"movement":[]}"#)]), "E_SCHEMA");
    let unknown = r#"{"movement":["tax_agrees"]}"#;
    assert_eq!(code(&[("order", r#"["account","account"]"#), ("checked_by", unknown)]), "E_CANON_SET");
    assert_eq!(code(&[("maps", r#"["no uri"]"#), ("checked_by", r#"{"movement":["b","a"]}"#)]), "E_CLASS_MEMBER");
    // Methods in the order of their names: `balance` before `movement`.
    let two = r#"{"movement":["b","a"],"balance":["Bank"]}"#;
    assert_eq!(code(&[("checked_by", two)]), "E_CANON_NAME");
    let two = r#"{"balance":["b","a"],"movement":["Bank"]}"#;
    assert_eq!(code(&[("checked_by", two)]), "E_CANON_SET");
    // The names that define makes have no checks and are none, also when an author writes them.
    assert_eq!(code(&[("checked_by", r#"{"super_movement":["bank_agrees"]}"#)]), "E_CLASS_MEMBER");
    assert_eq!(code(&[("checked_by", r#"{"movement":["super_bank_agrees"]}"#)]), "E_CLASS_MEMBER");
}

#[test]
fn a_describe_answer_shows_it_and_keeps_its_rules() {
    for (dir, prefix) in [("describe", "checks-"), ("invalid", "describe-checks-")] {
        for v in group(dir, prefix) {
            let id = str_of(&v, "id");
            let held = v.get("classes").and_then(Value::as_object).unwrap_or(&[]);
            let held: BTreeMap<String, ClassDescriptor> =
                held.iter().map(|(n, d)| (n.clone(), ClassDescriptor::from_value(d).unwrap())).collect();
            let got = check_describe(str_of(&v, "input").as_bytes(), &held);
            if is_valid(&v) {
                assert!(got.is_ok(), "{id}: {got:?}");
            } else {
                assert_eq!(got.unwrap_err().code_str(), str_of(&v, "error"), "{id}");
            }
        }
    }
}

// ---- the status -----------------------------------------------------------------------------------------------------------

/// 5.5: the worst of the four words whose count is not 0; `no_check` when all are 0; unfinished: `not_agreed` when that count
/// is not 0, and `not_checked` otherwise, whatever the other counts are. All 32 cases.
#[test]
fn the_status_is_worked_out_from_the_counts() {
    for bits in 0..32u64 {
        let n = [bits & 1, (bits >> 1) & 1, (bits >> 2) & 1, (bits >> 3) & 1].map(|b| b * 2200);
        let unfinished = bits & 16 != 0;
        let c = checks(n, &[], unfinished);
        let want = if n[2] > 0 {
            "not_agreed"
        } else if n[3] > 0 || unfinished {
            "not_checked"
        } else if n[1] > 0 {
            "explained"
        } else if n[0] > 0 {
            "agreed"
        } else {
            "no_check"
        };
        assert_eq!(word(c.status()), want, "{n:?} unfinished {unfinished}");
    }
}

#[test]
fn nothing_was_found_and_everything_was_looked_at_is_the_default() {
    let c = Checks::default();
    assert_eq!(c, checks([0; 4], &[], false));
    assert_eq!(word(c.status()), "no_check");
}

/// The status follows the counts when they change: nothing keeps an earlier one.
#[test]
fn the_status_moves_with_the_counts() {
    let mut c = checks([5, 0, 0, 0], &[], false);
    assert_eq!(word(c.status()), "agreed");
    c.not_checked = 1;
    assert_eq!(word(c.status()), "not_checked");
    c.not_checked = 0;
    c.unfinished = true;
    assert_eq!(word(c.status()), "not_checked");
}

// ---- another mesh's --------------------------------------------------------------------------------------------------------

#[test]
fn adding_sums_the_counts_and_keeps_unfinished() {
    let mut c = checks([1, 2, 1, 4], &["a.example/f(k: 2)"], false);
    add(&mut c, &checks([10, 20, 1, 40], &["a.example/f(k: 1)"], true));
    assert_eq!(c, checks([11, 22, 2, 44], &["a.example/f(k: 1)", "a.example/f(k: 2)"], true));
    // Unfinished stays, whatever is added after it.
    add(&mut c, &checks([1, 0, 0, 0], &[], false));
    assert!(c.unfinished);
    assert_eq!(c.agreed, 12);
}

#[test]
fn adding_no_check_adds_nothing() {
    let was = checks([3, 0, 1, 0], &["a.example/f(k: 1)"], false);
    let mut c = was.clone();
    add(&mut c, &Checks::default());
    assert_eq!(c, was);
    let mut c = Checks::default();
    add(&mut c, &was);
    assert_eq!(c, was);
}

/// The first ten of both together, each once, in the order of 5.5: a later one gives way to an earlier one of the other mesh.
#[test]
fn the_first_calls_are_the_first_of_both() {
    let call = |n: u32| format!("a.example/f(k: {n})");
    let list = |ns: &[u32]| ns.iter().map(|n| call(*n)).collect::<Vec<_>>();
    let of = |ns: &[u32], count| {
        let l = list(ns);
        checks([0, 0, count, 0], &l.iter().map(String::as_str).collect::<Vec<_>>(), false)
    };
    let mut c = of(&[11, 12, 13, 14, 15, 16, 17, 18, 19, 21], 30);
    add(&mut c, &of(&[10, 12, 20, 22], 4));
    assert_eq!(c.not_agreed, 34, "the counts are added, also where one call is named by both");
    assert_eq!(c.first_not_agreed, list(&[10, 11, 12, 13, 14, 15, 16, 17, 18, 19]));
}

/// JCS order (6.2) is that of UTF-16: a character above U+FFFF comes before U+FF5E, which byte order puts first.
#[test]
fn the_order_of_the_calls_is_that_of_utf_16() {
    let (high, low) = ("a.example/f(k: \"\u{1F600}\")", "a.example/f(k: \"\u{FF5E}\")");
    assert!(low < high, "bytes say the other order");
    let mut c = checks([0, 0, 1, 0], &[low], false);
    add(&mut c, &checks([0, 0, 1, 0], &[high], false));
    assert_eq!(c.first_not_agreed, [high, low]);
    let body = |a: &str, b: &str| {
        let q = |s: &str| String::from_utf8(Value::String(s.to_string()).to_jcs()).unwrap();
        format!(
            r#"{{"agreed":0,"explained":0,"first_not_agreed":[{},{}],"not_agreed":2,"not_checked":0,"status":"not_agreed"}}"#,
            q(a),
            q(b)
        )
    };
    assert_eq!(ok_with(&body(high, low)).unwrap().checks, Some(c));
    assert_eq!(ok_with(&body(low, high)).unwrap_err(), ErrorCode::Envelope);
}

/// The vectors of 16.10 in which another mesh says something: what this mesh knows itself, and the other's, together.
#[test]
fn the_vectors_of_another_mesh_add_up() {
    // The checks of the cells here: day 1 of `above`; nothing of `all`, whose cells are all elsewhere; four cells of `beside`.
    let here = [
        ("elsewhere-not-known", [1, 0, 0, 0], ""),
        ("elsewhere", [1, 0, 0, 0], ""),
        ("elsewhere-no-check", [1, 0, 0, 0], ""),
        ("elsewhere-unfinished", [1, 0, 0, 0], ""),
        ("elsewhere-one-function", [0; 4], ""),
        ("elsewhere-two-functions", [0; 4], ""),
        ("elsewhere-some-known", [0; 4], ""),
        ("elsewhere-known-to-have-none", [1, 1, 1, 1], "books.example.org/page/said(n: 2)"),
    ];
    assert_eq!(group("checks", "elsewhere").len(), here.len());
    for (name, n, first) in here {
        let v = common::vector_by_id(&format!("checks/{name}"));
        let mut c = checks(n, &if first.is_empty() { vec![] } else { vec![first] }, false);
        let mut unknown = std::collections::BTreeSet::new();
        for (call, x) in v.get("elsewhere").and_then(Value::as_object).unwrap() {
            match x {
                // One for each function, not for each of its cells.
                Value::Null => {
                    unknown.insert(call.split('(').next().unwrap().to_string());
                }
                x => add(&mut c, &said(x)),
            }
        }
        for _ in unknown {
            add(&mut c, &checks([0, 0, 0, 1], &[], false));
        }
        let want = v.get("checks").unwrap();
        assert_eq!(c, said(want), "{name}");
        assert_eq!(word(c.status()), str_of(want, "status"), "{name}");
    }
}

// ---- in an answer ---------------------------------------------------------------------------------------------------------

/// The counts are the integers of 5.5, up to 2^53 - 1.
#[test]
fn the_largest_count() {
    let with = |n: &str| {
        ok_with(&format!(r#"{{"agreed":{n},"explained":0,"not_agreed":0,"not_checked":0,"status":"agreed"}}"#))
    };
    assert_eq!(with("9007199254740991").unwrap().checks, Some(checks([(1 << 53) - 1, 0, 0, 0], &[], false)));
    for n in ["9007199254740992", "01", "1e0", "-0", "true", "null"] {
        // `01` is no JSON, and is refused as such.
        assert!(with(n).is_err(), "{n}");
        if n != "01" {
            assert_eq!(with(n).unwrap_err(), ErrorCode::Envelope, "{n}");
        }
    }
}

/// Exactly ten are accepted beside a larger count, and no more calls than do not agree.
#[test]
fn ten_calls_beside_a_larger_count() {
    let calls: Vec<String> = (10..20).map(|n| format!(r#""a.example/f(k: {n})""#)).collect();
    let with = |list: &str, n: u32| {
        ok_with(&format!(
            r#"{{"agreed":0,"explained":0,"first_not_agreed":[{list}],"not_agreed":{n},"not_checked":0,"status":"not_agreed"}}"#
        ))
    };
    let got = with(&calls.join(","), 2200).unwrap().checks.unwrap();
    assert_eq!((got.first_not_agreed.len(), got.not_agreed), (10, 2200));
    assert_eq!(with(&calls.join(","), 9).unwrap_err(), ErrorCode::Envelope, "more calls than do not agree");
    assert_eq!(with("1", 2200).unwrap_err(), ErrorCode::Envelope, "a call is a string");
}

/// Set by a mesh on an answer it makes: written with the status, all four counts, and nothing that is not there.
#[test]
fn a_mesh_writes_it_beside_a_value() {
    let v = common::vector_by_id("envelope/checks-not-said");
    let mut a = answer(&v).unwrap();
    assert_eq!(a.checks, None);
    for (c, want) in [
        (Checks::default(), r#"{"agreed":0,"explained":0,"not_agreed":0,"not_checked":0,"status":"no_check"}"#),
        (
            checks([7, 0, 1, 0], &["a.example/f(k: 1)"], true),
            r#"{"agreed":7,"explained":0,"first_not_agreed":["a.example/f(k: 1)"],"not_agreed":1,"not_checked":0,"status":"not_agreed","unfinished":true}"#,
        ),
    ] {
        a = a.with_checks(c.clone()).unwrap();
        let body = a.to_json();
        let got = parse(std::str::from_utf8(&body).unwrap()).get("checks").unwrap().to_jcs();
        assert_eq!(String::from_utf8(got).unwrap(), want);
        let req = v.get("request").unwrap();
        assert_eq!(check_answer(200, &body, &keys(&v), &request(req)).unwrap().checks, Some(c));
        let not_asked = Request::new(str_of(req, "cell_id"), req.get("asof").and_then(Value::as_str)).unwrap();
        assert_eq!(check_answer(200, &body, &keys(&v), &not_asked).unwrap_err().code(), ErrorCode::Envelope);
    }
}

#[test]
fn the_words_of_the_status() {
    let words = ["no_check", "agreed", "explained", "not_checked", "not_agreed"];
    let all = [
        CheckStatus::NoCheck,
        CheckStatus::Agreed,
        CheckStatus::Explained,
        CheckStatus::NotChecked,
        CheckStatus::NotAgreed,
    ];
    for (s, name) in all.into_iter().zip(words) {
        assert_eq!((word(s), CheckStatus::from_name(name)), (name, Some(s)));
    }
    assert_eq!(CheckStatus::from_name("Agreed"), None);
}

/// It is beside a value only: refused in every answer without one, also when it was asked for.
#[test]
fn it_is_refused_beside_an_answer_without_a_value() {
    let none = r#""checks":{"agreed":0,"explained":0,"not_agreed":0,"not_checked":0,"status":"no_check"}"#;
    assert_eq!(Answer::not_covered().with_checks(Checks::default()).unwrap_err().code(), ErrorCode::Envelope);
    let r = asked(Request::new(&"a".repeat(64), None).unwrap());
    for (status, rest) in [
        (404, r#""outcome":"not_covered""#),
        (404, r#""fault":"E_FORMULA_DIV_ZERO","outcome":"not_covered""#),
        (403, r#""outcome":"unlicensed""#),
        (429, r#""outcome":"rate_limited","retry_after_seconds":5"#),
        (500, r#""error":"E_EVAL_UNAVAILABLE","outcome":"error""#),
        (400, r#""error":"E_CANON_NUMBER","outcome":"bad_request""#),
    ] {
        assert!(check_answer(status, format!("{{{rest}}}").as_bytes(), &Keys::new(), &r).is_ok(), "{rest}");
        let e = check_answer(status, format!("{{{none},{rest}}}").as_bytes(), &Keys::new(), &r).unwrap_err();
        assert_eq!(e.code(), ErrorCode::Envelope, "{rest}");
    }
}
