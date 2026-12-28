//! Vector runner for `datumesh-core` (SPEC 11), shared by the `datumesh-cli` binary and the
//! conformance tests.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use datumesh_core::json::{self, Value};
use datumesh_core::lexical;
use datumesh_core::{
    check_answer, check_batch, check_define, check_describe, check_describe_with, check_entitlement, check_find_result,
    check_slice_answer, check_whatif_cells, define_class, format_reference, https_url, inherit_licence, key_id,
    parse_object_key, parse_reference, resolve_mesh, resolved_unit_value, sha256_hex, verify, Answer, Batch, Cell,
    ClassDescriptor, ClassEnv, Declarations, Error, ErrorCode, FunctionDescriptor, KeyNormalisation, Keys, Manifest,
    MapResolver, Receipt, Reference, Request, Retrieval, Scalar, Slice, SliceRequest,
};

/// The vector kinds this runner skips: those for formula evaluators (SPEC 11, `spec-0.4.0`; `call` since
/// `spec-0.4.2`), and since `spec-0.7.1` the kinds of the files host (9.10: `files`, `files-bindings`,
/// `files-versions`, `files-members`, `catalog`, `asof-pick`) and `key-not-held` (5.6), which a verifier library
/// does not run. The kinds of `spec-0.5.0` that a verifier library does run are `class`, `normalisation`, `key`,
/// `describe` and `define`, besides the new `envelope`, `mesh`, `function`, `licence` and `entitlement` vectors.
/// `subclass` (the class layer, provisional) is a formula evaluator's too, and so is `checks` (16.10, provisional).
/// `run-vectors` answers each with `{"error": null, "id": …, "skipped": <kind>}` and `check` counts them as skipped.
pub const SKIPPED_KINDS: [&str; 14] = [
    "formula",
    "formula-eval",
    "excel",
    "decimal",
    "call",
    "subclass",
    "checks",
    "files",
    "files-bindings",
    "files-versions",
    "files-members",
    "catalog",
    "asof-pick",
    "key-not-held",
];

/// The reason each kind of [`SKIPPED_KINDS`] is skipped (kind, reason), spec-0.7.1. The files kinds and
/// `key-not-held` are checked by the reference checker tools/files.py, not by a verifier library.
pub const SKIP_REASONS: [(&str, &str); 14] = [
    ("formula", "a formula vector (SPEC 15): a verifier library does not evaluate formulas, tools/formula.py does"),
    ("formula-eval", "a formula evaluation vector (SPEC 15): a verifier library does not evaluate formulas"),
    ("excel", "an Excel function vector (SPEC 15): a formula evaluator's, not a verifier library's"),
    ("decimal", "a decimal arithmetic vector (SPEC 15): a formula evaluator's, not a verifier library's"),
    ("call", "a call vector (5.9, SPEC 15): a formula evaluator's, not a verifier library's"),
    ("subclass", "a subclass's definition with its formulas (16.3): it needs define, and datumesh-formula runs it"),
    ("checks", "the checks of a figure (16.10): a formula evaluator's, not a verifier library's"),
    ("files", "a files document (9.10): checked by the reference checker tools/files.py, not a verifier library"),
    ("files-bindings", "an index of name bindings (9.10): checked by the reference checker tools/files.py"),
    ("files-versions", "an index of versions (9.10): checked by the reference checker tools/files.py"),
    ("files-members", "an index of slice members (9.10): checked by the reference checker tools/files.py"),
    ("catalog", "a publisher's catalogue (9.10): checked by the reference checker tools/files.py"),
    ("asof-pick", "the version picked at an asof from a versions file (9.10): checked by tools/files.py"),
    (
        "key-not-held",
        "the 404 body of the convenience routes (5.6): checked by tools/files.py, never a protocol envelope",
    ),
];

/// Whether a vector is of a kind this runner skips ([`SKIPPED_KINDS`]).
pub fn skipped(v: &Value) -> bool {
    SKIPPED_KINDS.contains(&v.get("kind").and_then(Value::as_str).unwrap_or(""))
}

/// The mesh host URI vectors map to (SPEC 11).
pub const MESH: &str = "mesh.example";

fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

/// Serialises a value as one JSON line. U+2028 and U+2029 are escaped so that line-oriented
/// tools do not split the line; the JSON value is unchanged.
pub fn line(v: &Value) -> String {
    jcs_text(v).replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029")
}

/// The JCS serialisation as text (always UTF-8).
fn jcs_text(v: &Value) -> String {
    String::from_utf8_lossy(&v.to_jcs()).into_owned()
}

/// Reads vector lines from stdin and writes one result line per vector to stdout.
pub fn run_vectors() -> ExitCode {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for l in stdin.lock().lines() {
        let Ok(l) = l else { return ExitCode::from(2) };
        if l.trim().is_empty() {
            continue;
        }
        let result = match json::parse(l.as_bytes()) {
            Ok(vector) => {
                let id = vector.get("id").cloned().unwrap_or(Value::Null);
                let mut m = vec![("id".to_string(), id)];
                if skipped(&vector) {
                    m.push(("error".into(), Value::Null));
                    m.push(("skipped".into(), vector.get("kind").cloned().unwrap_or(Value::Null)));
                    if writeln!(out, "{}", line(&Value::Object(m))).is_err() {
                        return ExitCode::from(2);
                    }
                    continue;
                }
                match run_guarded(&vector) {
                    Ok(outputs) => {
                        m.push(("error".into(), Value::Null));
                        m.extend(outputs);
                    }
                    Err(e) => m.push(("error".into(), s(e.code_str()))),
                }
                Value::Object(m)
            }
            Err(e) => Value::Object(vec![
                ("id".into(), Value::Null),
                ("error".into(), s("E_VECTOR")),
                ("detail".into(), s(&e.to_string())),
            ]),
        };
        if writeln!(out, "{}", line(&result)).is_err() {
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

/// Output fields of one vector, in order.
pub type Outputs = Vec<(String, Value)>;

fn vector_error(detail: &str) -> Error {
    Error::new(ErrorCode::Schema, "vector", format!("malformed vector: {detail}"))
}

fn input_bytes(v: &Value) -> Result<Vec<u8>, Error> {
    if let Some(t) = v.get("input").and_then(Value::as_str) {
        return Ok(t.as_bytes().to_vec());
    }
    let hex = v.get("input_hex").and_then(Value::as_str).ok_or_else(|| vector_error("no input"))?;
    decode_hex(hex).ok_or_else(|| vector_error("bad input_hex"))
}

fn decode_hex(h: &str) -> Option<Vec<u8>> {
    if !h.len().is_multiple_of(2) {
        return None;
    }
    (0..h.len()).step_by(2).map(|i| h.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok())).collect()
}

fn canon_outputs(canonical: Vec<u8>) -> Outputs {
    let hash = sha256_hex(&canonical);
    vec![("canonical".into(), s(&String::from_utf8_lossy(&canonical))), ("sha256".into(), s(&hash))]
}

fn keys_from_env(keys: Option<&Value>) -> Keys {
    let mut out = Keys::new();
    for (host, env) in keys.and_then(Value::as_object).unwrap_or(&[]) {
        let https = env.get("https");
        let status = https.and_then(|h| h.get("status"));
        match status.and_then(Value::as_number_text) {
            Some(n) => {
                let code = n.parse::<u16>().unwrap_or(0);
                let body = https.and_then(|h| h.get("body")).and_then(Value::as_str).map(str::as_bytes);
                out.insert_response(host, code, body);
            }
            _ => out.insert_unavailable(host),
        }
    }
    out
}

/// [`run`], with a panic (an unimplemented stub, a bug) reported as a vector failure,
/// `E_VECTOR`, instead of ending the process: the runner reports every vector.
pub fn run_guarded(v: &Value) -> Result<Outputs, Error> {
    match std::panic::catch_unwind(|| run(v)) {
        Ok(r) => r,
        Err(p) => {
            let what = p
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            Err(Error::new(ErrorCode::Schema, "vector", format!("E_VECTOR: panicked: {what}")))
        }
    }
}

/// Runs one vector: its outputs (SPEC 11) on success, or the error it raised.
pub fn run(v: &Value) -> Result<Outputs, Error> {
    let kind = v.get("kind").and_then(Value::as_str).unwrap_or("");
    match kind {
        "jcs" => Ok(canon_outputs(json::parse(&input_bytes(v)?)?.to_jcs())),
        "scalar" => Ok(canon_outputs(Scalar::from_json(&input_bytes(v)?)?.canonical())),
        "cell" => Ok(canon_outputs(Cell::from_json(&input_bytes(v)?)?.canonical())),
        // spec-0.4.2: a reference may be pinned.
        "ref" => Ok(canon_outputs(Reference::from_json(&input_bytes(v)?)?.canonical())),
        "function" => Ok(canon_outputs(FunctionDescriptor::from_json(&input_bytes(v)?)?.canonical())),
        "slice" => {
            // SPEC 11: a slice object or a manifest; an object with `members` is a manifest.
            let input = input_bytes(v)?;
            let parsed = json::parse(&input)?;
            if parsed.get("members").is_some() {
                let m = Manifest::from_value(&parsed)?;
                let mut out = canon_outputs(m.canonical());
                out.push(("slice_id".into(), s(m.slice().id())));
                out.push(("members_hash".into(), s(m.members_hash())));
                out.push(("entry".into(), s(&m.entry())));
                Ok(out)
            } else {
                let sl = Slice::from_value(&parsed)?;
                let mut out = canon_outputs(sl.canonical());
                out.push(("slice_id".into(), s(sl.id())));
                Ok(out)
            }
        }
        "uri" => {
            let uri = v.get("input").and_then(Value::as_str).ok_or_else(|| vector_error("no input"))?;
            let sig = v.get("signature").cloned().unwrap_or(Value::Null);
            let r = parse_reference(uri, &sig)?;
            let formatted = format_reference(&r);
            let mut out = vec![("object".to_string(), r.to_value())];
            out.extend(canon_outputs(r.canonical()));
            out.push(("https".into(), s(&https_url(MESH, &formatted)?)));
            Ok(out)
        }
        "keyid" => {
            let hex = v.get("input").and_then(Value::as_str).unwrap_or("");
            let raw = datumesh_core::lexical::check_hex(hex, 64, "$")
                .ok()
                .and_then(|()| decode_hex(hex))
                .and_then(|b| <[u8; 32]>::try_from(b).ok())
                .ok_or_else(|| Error::new(ErrorCode::CanonHex, "$", "a public key is 64 lowercase hex digits"))?;
            Ok(vec![("key_id".into(), s(&key_id(&raw)))])
        }
        "keys" => {
            let host = v.get("host").and_then(Value::as_str).unwrap_or("");
            let mut wrapped = vec![(host.to_string(), v.get("env").cloned().unwrap_or(Value::Null))];
            if host.is_empty() {
                wrapped.clear();
            }
            let keys = keys_from_env(Some(&Value::Object(wrapped)));
            let doc = keys.get_document(host)?;
            let mut out = vec![("key_ids".to_string(), Value::Array(doc.keys.key_ids().into_iter().map(s).collect()))];
            // spec-0.4.3: the document's declarations, when it has them.
            if let Some(d) = &doc.declarations {
                out.push(("declarations".into(), d.to_value()));
            }
            Ok(out)
        }
        "licence" => {
            // spec-0.4.3 (8.5): the input licences, the publisher's declarations ({} for none),
            // the function, issued and the mesh's own licence.
            let Some(Value::Array(ls)) = v.get("licences") else { return Err(vector_error("no licences")) };
            let licences: Vec<&str> = ls.iter().map(|l| l.as_str().unwrap_or("")).collect();
            let d = Declarations::from_value(v.get("declarations").unwrap_or(&Value::Object(Vec::new())))
                .map_err(|e| vector_error(&e.to_string()))?;
            let str_of = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("");
            // spec-0.5.0 (8.5): the arguments first, the first failure reported: each input
            // licence in order (E_CANON_LICENCE, then E_CANON_LIMIT), `fn`, `issued`, then the
            // mesh's own licence.
            for l in &licences {
                lexical::check_licence(l, "$.licences")?;
            }
            lexical::check_function_name(str_of("fn"), "$.fn")?;
            lexical::check_instant(str_of("issued"), "$.issued")?;
            lexical::check_licence(str_of("mesh_licence"), "$.mesh_licence")?;
            let r = inherit_licence(&licences, Some(&d), str_of("fn"), str_of("issued"), str_of("mesh_licence"));
            Ok(vec![
                ("licence".into(), r.licence.as_deref().map_or(Value::Null, s)),
                ("reason".into(), s(r.reason.as_str())),
            ])
        }
        "entitlement" => run_entitlement(v),
        "receipt" => run_receipt(v),
        "unit" => {
            let input = json::parse(&input_bytes(v)?)?;
            let shape_ok = matches!(&input, Value::Object(m) if m.len() == 2 && input.get("cell").is_some() && input.get("descriptor").is_some());
            if !shape_ok {
                return Err(Error::new(
                    ErrorCode::Schema,
                    "$",
                    "a unit input is an object with exactly cell and descriptor",
                ));
            }
            let d = input.get("descriptor").cloned().unwrap_or(Value::Null);
            let c = input.get("cell").cloned().unwrap_or(Value::Null);
            let unit = resolved_unit_value(&d, &c)?;
            Ok(vec![("unit".into(), unit.map_or(Value::Null, |u| s(&u)))])
        }
        "envelope" => {
            let body = input_bytes(v)?;
            let status = status_of(v);
            let keys = keys_from_env(v.get("keys"));
            let req = v.get("request").ok_or_else(|| vector_error("no request"))?;
            // spec-0.4.2: a request for the slice endpoint names a slice id.
            if req.get("slice_id").is_some() {
                let a = check_slice_answer(status, &body, &keys, &slice_request(req)?)?;
                return Ok(answer_outputs(&a));
            }
            let a = check_answer(status, &body, &keys, &request_of(req)?)?;
            Ok(answer_outputs(&a))
        }
        "batch" => {
            let body = input_bytes(v)?;
            let keys = keys_from_env(v.get("keys"));
            let reqs = match v.get("requests") {
                Some(Value::Array(a)) => a.iter().map(request_of).collect::<Result<Vec<_>, Error>>()?,
                _ => return Err(vector_error("no requests")),
            };
            batch_outputs(&check_batch(status_of(v), &body, &keys, &reqs)?)
        }
        // 5.9, provisional: the cells of one whatif request.
        "whatif-cells" => {
            let (body, keys) = (input_bytes(v)?, keys_from_env(v.get("keys")));
            let Some(Value::Array(cells)) = v.get("cells") else { return Err(vector_error("no cells")) };
            let overrides = v.get("overrides").ok_or_else(|| vector_error("no overrides"))?;
            let asof = v.get("asof").and_then(Value::as_str);
            let checks = asks_checks(v)?;
            let bad = |e: datumesh_core::InvalidRequest| vector_error(&e.to_string());
            let mut asked = Vec::new();
            for c in cells {
                known_members(c, &["cell_id", "request"])?;
                let text = |k: &str| c.get(k).and_then(Value::as_str).unwrap_or("");
                let r = Request::new(text("cell_id"), asof).and_then(|r| r.with_whatif(overrides, None));
                let r = r.map_err(bad)?;
                asked.push((text("request"), if checks { r.with_checks() } else { r }));
            }
            batch_outputs(&check_whatif_cells(status_of(v), &body, &keys, &asked).map_err(bad)??)
        }
        "mesh" => {
            // spec-0.4.1: the key and mesh documents' envs; an absent one is a failed retrieval.
            let host = v.get("host").and_then(Value::as_str).unwrap_or("");
            let env = v.get("env");
            let retrieval = |name: &str| {
                let https = env.and_then(|e| e.get(name)).and_then(|e| e.get("https"));
                match https.and_then(|h| h.get("status")).and_then(Value::as_number_text) {
                    Some(n) => Retrieval::Response {
                        status: n.parse::<u16>().unwrap_or(0),
                        body: https.and_then(|h| h.get("body")).and_then(Value::as_str).map(str::as_bytes),
                    },
                    None => Retrieval::Failed,
                }
            };
            let r = resolve_mesh(host, retrieval("keys"), retrieval("mesh"))?;
            let endpoints = r.mesh.endpoints.iter().map(|(k, u)| (k.clone(), s(u))).collect();
            let mut out =
                vec![("bindings".into(), s(&r.mesh.bindings)), ("endpoints".into(), Value::Object(endpoints))];
            // Provisional (5.9, 9.6): only when the document says it.
            if r.mesh.whatif_as_if_recorded {
                out.push(("whatif_rule".into(), s("as_if_recorded")));
            }
            Ok(out)
        }
        // spec-0.5.0 (16.2): define a class: `input` the descriptor as written, `name`, and the
        // definer's knowledge in `env` (method functions, known flattened classes, the definer).
        "class" => {
            let name = v.get("name").and_then(Value::as_str).ok_or_else(|| vector_error("no name"))?;
            let env = class_env(v.get("env"))?;
            let flat = define_class(name, &input_bytes(v)?, &env)?;
            let canonical = flat.canonical();
            Ok(vec![
                ("flattened".into(), s(&String::from_utf8_lossy(&canonical))),
                ("class_hash".into(), s(&sha256_hex(&canonical))),
            ])
        }
        // spec-0.5.0 (16.4): a pure check of `text` under `rule`.
        "normalisation" => {
            let rule = v.get("rule").and_then(Value::as_str).unwrap_or("");
            let rule = KeyNormalisation::from_name(rule).ok_or_else(|| vector_error("unknown rule"))?;
            let text = v.get("text").and_then(Value::as_str).ok_or_else(|| vector_error("no text"))?;
            rule.check(text)?;
            Ok(Vec::new())
        }
        // spec-0.5.0 (16.5): parse an object key string; output its decoded form.
        "key" => {
            let text = v.get("input").and_then(Value::as_str).ok_or_else(|| vector_error("no input"))?;
            let key = parse_object_key(text)?;
            let mut out = vec![("decoded".into(), key.to_value())];
            // Given the class hash (an input), also the object and its id (16.5, 6d5633e).
            if let Some(class_hash) = v.get("class_hash").and_then(Value::as_str) {
                out.push(("object".into(), key.object_value(class_hash)?));
                out.push(("object_id".into(), s(&key.object_id(class_hash)?)));
                // Echoed, as the reference's output form has it.
                out.push(("class_hash".into(), s(class_hash)));
            }
            Ok(out)
        }
        // spec-0.5.0 (16.8): check a describe answer against the classes held, by name.
        "describe" => {
            let mut held = BTreeMap::new();
            for (name, d) in v.get("classes").and_then(Value::as_object).unwrap_or(&[]) {
                held.insert(name.clone(), ClassDescriptor::from_value(d).map_err(|e| vector_error(&e.to_string()))?);
            }
            // The method functions the client holds, when the vector gives them (16.8 step 6).
            let mut functions = Vec::new();
            let given: &[Value] = match v.get("functions") {
                Some(Value::Array(a)) => a,
                _ => &[],
            };
            for f in given {
                functions.push(FunctionDescriptor::from_value(f).map_err(|e| vector_error(&e.to_string()))?);
            }
            if functions.is_empty() {
                check_describe(&input_bytes(v)?, &held)?;
            } else {
                check_describe_with(&input_bytes(v)?, &held, &functions)?;
            }
            Ok(Vec::new())
        }
        // The classes round (C2): a find result, a search result of the mesh's: publisher, source and facets are checked.
        "find-result" => {
            check_find_result(&input_bytes(v)?)?;
            Ok(Vec::new())
        }
        // spec-0.5.0 (2.5): the define-time check of a function under a name.
        "define" => {
            let name = v.get("name").and_then(Value::as_str).ok_or_else(|| vector_error("no name"))?;
            Ok(canon_outputs(check_define(name, &input_bytes(v)?)?.canonical()))
        }
        other => Err(vector_error(&format!("unknown kind {other:?}"))),
    }
}

fn status_of(v: &Value) -> u16 {
    v.get("status").and_then(Value::as_number_text).map_or(0, |n| n.parse::<u16>().unwrap_or(0))
}

/// A member a request description does not have, or one that is not a string where a string
/// is due, is a malformed description: the caller's error (5.5, fc870ab), a malformed vector.
/// `after` (a slice request) is an object and, since spec-0.6.0, `overrides` (the canonical
/// override array, 5.9) is an array: `Request::with_whatif` holds it to its shape.
fn known_members(req: &Value, names: &[&str]) -> Result<(), Error> {
    let Some(m) = req.as_object() else { return Err(vector_error("a request description is an object")) };
    for (k, v) in m {
        if !names.contains(&k.as_str()) {
            return Err(vector_error(&format!("a request description has no member {k:?}")));
        }
        if k != "after" && k != "checks" && k != "overrides" && !matches!(v, Value::String(_)) {
            return Err(vector_error(&format!("request member {k:?} is a string")));
        }
    }
    Ok(())
}

/// A request description of SPEC 11: `cell_id`, `asof`, `job` (spec-0.4.1), `fn_hash` and
/// `mesh` (spec-0.4.2), and since spec-0.6.0 `overrides` (the canonical array) and `solve` (the
/// vary cell id) of a request at the `whatif` endpoint. A malformed one is the caller's error.
fn request_of(req: &Value) -> Result<Request, Error> {
    known_members(req, &["cell_id", "asof", "checks", "job", "fn_hash", "mesh", "overrides", "solve"])?;
    let str_of = |k: &str| req.get(k).and_then(Value::as_str);
    let bad = |e: datumesh_core::InvalidRequest| vector_error(&e.to_string());
    let mut r = match str_of("job") {
        Some(job) => Request::with_job(str_of("cell_id").unwrap_or(""), str_of("asof"), job),
        None => Request::new(str_of("cell_id").unwrap_or(""), str_of("asof")),
    }
    .map_err(bad)?;
    if let Some(p) = str_of("fn_hash") {
        r = r.with_pin(p).map_err(bad)?;
    }
    if let Some(m) = str_of("mesh") {
        r = r.with_mesh(m).map_err(bad)?;
    }
    match (req.get("overrides"), str_of("solve")) {
        (Some(o), solve) => r = r.with_whatif(o, solve).map_err(bad)?,
        (None, Some(_)) => return Err(vector_error("solve without overrides")),
        (None, None) => {}
    }
    Ok(if asks_checks(req)? { r.with_checks() } else { r })
}

/// A slice request of SPEC 11: `slice_id`, `asof`, `fn_hash`, `mesh`, `after`, and (provisional) `checks`.
fn slice_request(req: &Value) -> Result<SliceRequest, Error> {
    known_members(req, &["slice_id", "asof", "checks", "fn_hash", "mesh", "after"])?;
    let str_of = |k: &str| req.get(k).and_then(Value::as_str);
    let bad = |e: datumesh_core::InvalidRequest| vector_error(&e.to_string());
    let mut r = SliceRequest::new(str_of("slice_id").unwrap_or(""), str_of("asof")).map_err(bad)?;
    if let Some(p) = str_of("fn_hash") {
        r = r.with_pin(p).map_err(bad)?;
    }
    if let Some(m) = str_of("mesh") {
        r = r.with_mesh(m).map_err(bad)?;
    }
    if let Some(after) = req.get("after") {
        let Value::Object(after) = after else { return Err(vector_error("after is an object")) };
        let mut a = std::collections::BTreeMap::new();
        for (k, x) in after {
            a.insert(k.clone(), Scalar::from_json(&x.to_jcs()).map_err(|e| vector_error(&e.to_string()))?);
        }
        r = r.with_after(a);
    }
    Ok(if asks_checks(req)? { r.with_checks() } else { r })
}

/// Whether a request description asks for the checks (16.10, provisional): `checks` is `true` when present.
fn asks_checks(req: &Value) -> Result<bool, Error> {
    match req.get("checks") {
        None => Ok(false),
        Some(Value::Bool(true)) => Ok(true),
        Some(_) => Err(vector_error("checks is true when present")),
    }
}

/// A batch's outputs (SPEC 11): `results`, one for each item, or the `outcome` of its refusal.
fn batch_outputs(batch: &Batch) -> Result<Outputs, Error> {
    match batch {
        Batch::Items(items) => {
            let results = items
                .iter()
                .map(|r| match r {
                    Ok(a) => Value::Object(answer_outputs(a)),
                    Err(e) => Value::Object(vec![("error".into(), s(e.code_str()))]),
                })
                .collect();
            Ok(vec![("results".into(), Value::Array(results))])
        }
        Batch::Refused(a) => Ok(vec![("outcome".into(), s(a.outcome.as_str()))]),
        _ => Err(vector_error("unknown batch answer")),
    }
}

/// An envelope's outputs (SPEC 11): `outcome`, and with a receipt `receipt_hash` and `trust`;
/// for a slice page, `results`: each member's `{outcome, receipt_hash, trust}`.
fn answer_outputs(a: &Answer) -> Outputs {
    let mut out = vec![("outcome".to_string(), s(a.outcome.as_str()))];
    // A not_covered withdrawal carries its receipt in `withdrawn` (spec-0.7.0).
    let hash = a.receipt.as_ref().map(|r| r.hash()).or(a.withdrawn.as_ref().map(|w| w.hash()));
    if let Some(h) = hash {
        out.push(("receipt_hash".into(), s(h)));
        if let Some(t) = a.trust {
            out.push(("trust".into(), s(t.as_str())));
        }
    }
    if let Some(p) = &a.page {
        let results = p.members.iter().map(|m| Value::Object(answer_outputs(m))).collect();
        out.push(("results".into(), Value::Array(results)));
    }
    out
}

fn run_receipt(v: &Value) -> Result<Outputs, Error> {
    let input = input_bytes(v)?;
    let keys = keys_from_env(v.get("keys"));
    let resolver = match v.get("recompute") {
        None => None,
        Some(rc) => {
            // SPEC 11: the descriptor is offered for the receipt's cell.fn_hash, and value is
            // what evaluating the receipt's own cell gives; without value, evaluation is
            // unavailable (E_EVAL_UNAVAILABLE). The descriptor is a JSON value, offered as its
            // JCS bytes (null as `null`, a string as its JSON serialisation): only an absent
            // member is unavailable. A receipt too broken to name its cell fails before step 7
            // and never asks.
            let value = match rc.get("value") {
                Some(v) => Some(Scalar::from_json(&v.to_jcs())?),
                None => None,
            };
            let cell = json::parse(&input).ok().and_then(|r| r.get("cell").cloned());
            let mut m = MapResolver::new();
            if let (Some(d), Some(h)) = (rc.get("descriptor"), cell.as_ref().and_then(|c| c.get("fn_hash"))) {
                m.insert_descriptor(h.as_str().unwrap_or(""), d.to_jcs());
            }
            for (h, r) in rc.get("inputs").and_then(Value::as_object).unwrap_or(&[]) {
                m.insert_receipt(h.as_str(), r.as_str().unwrap_or("").as_bytes());
            }
            // spec-0.4.0: manifests by entry, and the lineage reported with the value.
            for (e, t) in rc.get("manifests").and_then(Value::as_object).unwrap_or(&[]) {
                m.insert_manifest(e.as_str(), t.as_str().unwrap_or("").as_bytes());
            }
            if let (Some(value), Some(c)) = (value, cell.as_ref().and_then(|c| Cell::from_value(c).ok())) {
                m.insert_value(c.id(), value);
                if let Some(Value::Array(l)) = rc.get("lineage") {
                    m.insert_lineage(c.id(), l.iter().filter_map(Value::as_str));
                }
            }
            Some(m)
        }
    };
    let blob = match v.get("blob_hex").and_then(Value::as_str) {
        Some(h) => Some(decode_hex(h).ok_or_else(|| vector_error("bad blob_hex"))?),
        None => None,
    };
    let result = verify(&input, &keys, resolver.as_ref().map(|r| r as &dyn datumesh_core::Resolver), blob.as_deref());
    if !result.ok {
        if let Some(e) = result.error() {
            return Err(e);
        }
    }
    // A receipt or a withdrawal (spec-0.7.0): the payload and sig are the same members for both.
    let mut out = canon_outputs(datumesh_core::receipt_payload(&input)?);
    let sig = json::parse(&input)?.get("sig").and_then(Value::as_str).unwrap_or("").to_string();
    out.push(("sig".into(), s(&sig)));
    out.push(("level".into(), s(result.level.map_or("", |l| l.as_str()))));
    if blob.is_some() {
        out.push(("blob_checked".into(), Value::Bool(result.blob_checked)));
    }
    // The codes reported with success (E_EVAL_UNAVAILABLE, E_INPUT_SUPERSEDED); absent
    // otherwise.
    if let Some(code) = result.code {
        out.push(("code".into(), s(code.as_str())));
    }
    Ok(out)
}

/// An entitlement vector (SPEC 11, `spec-0.4.3`): R verified through step 6 of 10.1 first (as
/// the reference does), K the key document of the host of R's `cell.ns`, and L by following R's
/// inputs through `receipts` and `manifests`, slice members included, each input receipt
/// verified through step 6 with its own codes. An input the vector does not supply, or one
/// supplied under another hash, is a malformed vector.
fn run_entitlement(v: &Value) -> Result<Outputs, Error> {
    let input = input_bytes(v)?;
    let keys = keys_from_env(v.get("keys"));
    let checked = verify(&input, &keys, None, None);
    if let Some(e) = checked.error() {
        return Err(e);
    }
    let r = Receipt::from_json(&input)?;
    let k = keys.get_document(r.cell().ns.split('/').next().unwrap_or(""))?;
    // spec-0.5.0 (11, 10.1 step 7.5): an input the vector does not supply (a receipt, a
    // manifest, a member of a slice), or supplies under another hash, cannot be obtained:
    // E_INPUT_UNAVAILABLE; one obtained but not signature-valid is E_INPUT_INVALID.
    let unavailable = |what: String| Error::new(ErrorCode::InputUnavailable, "$.inputs", what);
    let text = |group: &str, key: &str| -> Result<Vec<u8>, Error> {
        v.get(group)
            .and_then(|m| m.get(key))
            .and_then(Value::as_str)
            .map(|t| t.as_bytes().to_vec())
            .ok_or_else(|| unavailable(format!("{group} has no {key}")))
    };
    let licence_of = |h: &str| -> Result<String, Error> {
        let bytes = text("receipts", h)?;
        let res = verify(&bytes, &keys, None, None);
        if let Some(e) = res.error() {
            return Err(Error::new(ErrorCode::InputInvalid, e.path(), e.detail()));
        }
        if res.hash.as_deref() != Some(h) {
            return Err(unavailable(format!("the receipt given for {h} has another hash")));
        }
        Ok(Receipt::from_json(&bytes)?.licence().to_string())
    };
    let mut licences = Vec::new();
    for e in r.inputs() {
        if e.starts_with("slice:") {
            let m = Manifest::from_value(&json::parse(&text("manifests", e)?)?)?;
            if m.entry() != *e {
                return Err(unavailable(format!("the manifest given for {e} is another slice's")));
            }
            for h in m.members() {
                licences.push(licence_of(h)?);
            }
        } else {
            licences.push(licence_of(e)?);
        }
    }
    let ent = check_entitlement(&r, &licences, k).map_err(|e| vector_error(&e.to_string()))?;
    Ok(vec![("entitled".into(), Value::Bool(ent.entitled)), ("reason".into(), s(ent.reason.as_str()))])
}

fn expected_outputs(kind: &str) -> &'static [&'static str] {
    match kind {
        "jcs" | "scalar" | "cell" | "ref" | "function" => &["canonical", "sha256"],
        "uri" => &["object", "canonical", "sha256", "https"],
        "keyid" => &["key_id"],
        "keys" => &["key_ids", "declarations"],
        "licence" => &["licence", "reason"],
        "entitlement" => &["entitled", "reason"],
        "receipt" => &["canonical", "sha256", "sig", "level", "blob_checked", "code"],
        "unit" => &["unit"],
        "envelope" => &["outcome", "trust", "receipt_hash", "results"],
        "batch" | "whatif-cells" => &["results", "outcome"],
        "slice" => &["canonical", "sha256", "slice_id", "members_hash", "entry"],
        "mesh" => &["bindings", "endpoints"],
        "class" => &["flattened", "class_hash"],
        "key" => &["decoded", "object", "object_id"],
        "define" => &["canonical", "sha256"],
        _ => &[],
    }
}

/// Compares one vector; returns problems (empty when it passes).
pub fn check_vector(v: &Value) -> Vec<String> {
    let kind = v.get("kind").and_then(Value::as_str).unwrap_or("");
    let valid = matches!(v.get("valid"), Some(Value::Bool(true)));
    let got = run_guarded(v);
    let mut problems = Vec::new();
    match (valid, got) {
        (true, Ok(out)) => {
            let out: BTreeMap<String, Value> = out.into_iter().collect();
            for f in expected_outputs(kind) {
                let want = v.get(f);
                let have = out.get(*f);
                // Mesh vectors carry their outputs since 3f79313 (DEFECTS.md RS-38); before, they
                // did not, and an absent one is not compared.
                if kind == "mesh" && want.is_none() {
                    continue;
                }
                let same = match (want, have) {
                    (None, None) => true,
                    (Some(w), Some(h)) => w.to_jcs() == h.to_jcs(),
                    _ => false,
                };
                if !same {
                    let show = |x: Option<&Value>| x.map_or("(absent)".to_string(), jcs_text);
                    problems.push(format!("{f}: expected {}, got {}", show(want), show(have)));
                }
            }
        }
        (true, Err(e)) => problems.push(format!("expected success, got {e}")),
        (false, Ok(_)) => problems
            .push(format!("expected {}, got success", v.get("error").and_then(Value::as_str).unwrap_or("an error"))),
        (false, Err(e)) => {
            let want = v.get("error").and_then(Value::as_str).unwrap_or("");
            if e.code_str() != want {
                problems.push(format!("expected {want}, got {e}"));
            }
        }
    }
    problems
}

/// Collects every `.json` file under `dir`.
pub fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let p = entry?.path();
        if p.is_dir() {
            collect(&p, out)?;
        } else if p.extension().is_some_and(|e| e == "json") {
            out.push(p);
        }
    }
    Ok(())
}

/// Checks every vector file under `dir`, printing a report like the reference tool's `check`;
/// vectors of the [`SKIPPED_KINDS`] are counted apart.
pub fn check(dir: &Path) -> ExitCode {
    let mut files = Vec::new();
    if let Err(e) = collect(dir, &mut files) {
        eprintln!("cannot read {}: {e}", dir.display());
        return ExitCode::from(2);
    }
    files.sort();
    // A panic in the library is reported as a failure of that vector (see `run_guarded`).
    std::panic::set_hook(Box::new(|_| {}));
    let mut passed = 0;
    let mut skips = 0;
    for f in &files {
        let problems = match std::fs::read(f)
            .map_err(|e| e.to_string())
            .and_then(|b| json::parse(&b).map_err(|e| e.to_string()))
        {
            Ok(v) if skipped(&v) => {
                skips += 1;
                continue;
            }
            Ok(v) => check_vector(&v),
            Err(e) => vec![format!("unreadable vector: {e}")],
        };
        if problems.is_empty() {
            passed += 1;
        } else {
            println!("FAIL {}", f.display());
            for p in problems {
                println!("     {p}");
            }
        }
    }
    let total = files.len() - skips;
    if skips > 0 {
        println!("{skips} vectors skipped (kinds a verifier library does not run: {})", SKIPPED_KINDS.join(", "));
    }
    println!("{passed}/{total} vectors pass");
    if passed == total {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The class environment of a `class` vector (SPEC 11): `env.functions`, an array of function
/// descriptors; `env.classes`, an array of flattened class descriptors; `env.definer`; `env.generated`,
/// optional, the `super_` methods define made for the class (16.3). A descriptor of `env` that does not
/// parse is a malformed vector.
fn class_env(env: Option<&Value>) -> Result<ClassEnv, Error> {
    let env = env.ok_or_else(|| vector_error("no env"))?;
    let definer = env.get("definer").and_then(Value::as_str).ok_or_else(|| vector_error("no env.definer"))?;
    let mut out = ClassEnv::new(definer);
    let bad = |what: &str, e: Error| vector_error(&format!("env.{what}: {e}"));
    if let Some(Value::Array(fs)) = env.get("functions") {
        for f in fs {
            out.insert_function(FunctionDescriptor::from_value(f).map_err(|e| bad("functions", e))?);
        }
    }
    if let Some(Value::Array(cs)) = env.get("classes") {
        for c in cs {
            out.insert_class(ClassDescriptor::from_value(c).map_err(|e| bad("classes", e))?);
        }
    }
    if let Some(Value::Array(ms)) = env.get("generated") {
        out.allow_generated(&ms.iter().filter_map(Value::as_str).collect::<Vec<_>>());
    }
    Ok(out)
}
