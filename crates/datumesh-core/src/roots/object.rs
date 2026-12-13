//! The signed root object (8), one job under one host (8.3) and the result's licence (8.4).

use super::form::{check_job, count, hex_of};
use super::{fail, Code, RootError, RootResult};
use crate::json::Value;
use crate::lexical::{self, to_hex};
use crate::{inherit_licence, sha256, verify_ed25519, ErrorCode, Keys, LicenceReason};

const REQUIRED: [&str; 16] = [
    "version",
    "kind",
    "job",
    "manifest_root",
    "root",
    "inputs_root",
    "asof",
    "issued",
    "computed_by",
    "licence",
    "arithmetic",
    "cells",
    "entries",
    "parts",
    "part_bits",
    "sig",
];
const OPTIONAL: [&str; 2] = ["beacon", "time"];

fn schema<T>(detail: &str) -> RootResult<T> {
    fail(Code::Spec(ErrorCode::Schema), detail)
}

/// Exactly the members `req`, an object (`E_SCHEMA` otherwise).
fn exact(v: Option<&Value>, req: &[&str]) -> RootResult<()> {
    match v.and_then(Value::as_object) {
        Some(ms) if ms.len() == req.len() && req.iter().all(|k| v.is_some_and(|v| v.get(k).is_some())) => Ok(()),
        _ => schema("members of the form"),
    }
}

/// RFC 4648 4 with padding, non-empty: `(?:[A-Za-z0-9+/]{4})*(?:[A-Za-z0-9+/]{2}==|[A-Za-z0-9+/]{3}=)?`.
fn is_base64(s: &str) -> bool {
    let b = s.as_bytes();
    if b.is_empty() || !b.len().is_multiple_of(4) {
        return false;
    }
    let pads = b.iter().rev().take_while(|&&c| c == b'=').count();
    pads <= 2 && b[..b.len() - pads].iter().all(|&c| c.is_ascii_alphanumeric() || c == b'+' || c == b'/')
}

/// The object's JCS text without `sig` and `time`: what the id hashes and the signature covers (8.1).
fn body(object: &Value) -> Vec<u8> {
    let ms = object.as_object().unwrap_or(&[]);
    Value::Object(ms.iter().filter(|(k, _)| k != "sig" && k != "time").cloned().collect()).to_jcs()
}

/// 8, 8.2 (9.1 step 0): the root object's members and forms (`E_SCHEMA`), `asof <= issued`
/// (`E_TIME_ORDER`), the key `computed_by` names (`E_KEY_UNAVAILABLE` or `E_KEY_DOC` for a host
/// whose document is missing or malformed, `E_KEY_UNKNOWN` for a key it lacks, E11), the key window at `issued` (`E_KEY_NOT_VALID`), the signature over the JCS text
/// whose SHA-256 is the id (`E_SIGNATURE`), and the interim time rule: a key with `valid_to` is
/// `E_ROOT_TIME`, token or not. Ok: the id, 64 hex.
pub fn check_object(object: &Value, keys: &Keys) -> RootResult<String> {
    let s = Code::Spec(ErrorCode::Schema);
    let Some(ms) = object.as_object() else {
        return schema("the root object is an object");
    };
    if ms.iter().any(|(k, _)| !REQUIRED.contains(&k.as_str()) && !OPTIONAL.contains(&k.as_str()))
        || REQUIRED.iter().any(|k| object.get(k).is_none())
        || REQUIRED.iter().any(|k| !matches!(object.get(k), Some(Value::String(_))))
    {
        return schema("members and forms");
    }
    let get = |k: &str| object.get(k).unwrap_or(&Value::Null);
    let st = |k: &str| get(k).as_str().unwrap_or("");
    if st("version") != super::VERSION || st("kind") != "result" || st("arithmetic") != "decimal34" {
        return schema("version, kind or arithmetic");
    }
    for k in ["cells", "entries", "parts"] {
        count(get(k), 1, None, s)?;
    }
    count(get("part_bits"), 0, Some(32), s)?;
    for k in ["job", "manifest_root", "root", "inputs_root"] {
        hex_of(get(k), 64, s)?;
    }
    hex_of(get("sig"), 128, s)?;
    for k in ["asof", "issued"] {
        if lexical::check_instant(st(k), "$").is_err() {
            return schema("an instant");
        }
    }
    if lexical::check_licence(st("licence"), "$").is_err() {
        return schema("licence");
    }
    if let Some(b) = object.get("beacon") {
        exact(Some(b), &["chain", "round"])?;
        hex_of(b.get("chain").unwrap_or(&Value::Null), 64, s)?;
        count(b.get("round").unwrap_or(&Value::Null), 0, None, s)?;
    }
    if let Some(t) = object.get("time") {
        exact(Some(t), &["rfc3161"])?;
        match t.get("rfc3161") {
            Some(Value::Array(toks)) if !toks.is_empty() && toks.iter().all(|x| x.as_str().is_some_and(is_base64)) => {}
            _ => return schema("time.rfc3161 is a list of base64 tokens"),
        }
    }
    if st("asof") > st("issued") {
        return fail(Code::Spec(ErrorCode::TimeOrder), "asof is after issued");
    }
    let (host, kid) = st("computed_by").split_once('#').unwrap_or((st("computed_by"), ""));
    let doc = keys.get(host).map_err(RootError::from)?;
    let key = doc.key(kid).ok_or_else(|| {
        RootError::new(Code::Spec(ErrorCode::KeyUnknown), "$.computed_by", "no such key in the host's document")
    })?;
    if !key.usable_at(st("issued")) {
        return fail(Code::Spec(ErrorCode::KeyNotValid), "issued is outside the key's window");
    }
    let text = body(object);
    let mut sig = [0u8; 64];
    for (i, b) in sig.iter_mut().enumerate() {
        *b = u8::from_str_radix(&st("sig")[2 * i..2 * i + 2], 16).unwrap_or(0);
    }
    if !verify_ed25519(&key.public, &text, &sig) {
        return fail(Code::Spec(ErrorCode::Signature), "the signature does not verify");
    }
    if key.valid_to.is_some() {
        return fail(
            Code::RootTime,
            "a key with valid_to needs a time token; none is accepted until token vectors exist",
        );
    }
    Ok(to_hex(&sha256(&text)))
}

/// 8.3 (N5): the objects are each checked by [`check_object`], and two of one host (the host
/// of `computed_by`) with one `job` and another `root` or `manifest_root` are `E_ROOT_JOB`.
pub fn check_one_job(objects: &[&Value], keys: &Keys) -> RootResult<()> {
    let mut seen: Vec<(String, String, String, String)> = Vec::new();
    for o in objects {
        check_object(o, keys)?;
        let st = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let host = st("computed_by").split('#').next().unwrap_or("").to_string();
        let (job, root, manifest) = (st("job"), st("root"), st("manifest_root"));
        if seen.iter().any(|(h, j, r, m)| *h == host && *j == job && (*r != root || *m != manifest)) {
            return fail(Code::RootJob, "two roots of one host for one job");
        }
        seen.push((host, job, root, manifest));
    }
    Ok(())
}

/// 8.4 with E2 and E6: the job's form is checked (`E_ROOT_MANIFEST`), then SPEC 8.5's inheritance
/// with the `name` of the last entry of the job's `functions` as the function name. A refusal is
/// `E_ROOT_LICENCE`. The declarations are those of the key document of the host of that function's
/// namespace, read from `keys`, and only when they decide (one restricted licence, no share-alike
/// one): a document that is not held is `E_KEY_UNAVAILABLE`, a malformed one `E_KEY_DOC`.
pub fn result_licence(
    job: &Value,
    licences: &[&str],
    keys: &Keys,
    issued: &str,
    own_licence: &str,
) -> RootResult<String> {
    check_job(job)?;
    let last = match job.get("functions") {
        Some(Value::Array(f)) => f.last().and_then(|f| f.get("name")).and_then(Value::as_str).unwrap_or(""),
        _ => "",
    };
    let mut r = inherit_licence(licences.iter(), None, last, issued, own_licence);
    if r.reason == LicenceReason::NotDeclared {
        let ns = last.rsplit_once('/').map_or(last, |(ns, _)| ns);
        let doc = keys.get_document(ns.split('/').next().unwrap_or(ns)).map_err(RootError::from)?;
        r = inherit_licence(licences.iter(), doc.declarations.as_ref(), last, issued, own_licence);
    }
    match r.licence {
        Some(l) => Ok(l),
        None => fail(Code::RootLicence, format!("no licence for the result: {:?}", r.reason)),
    }
}

/// The 128-hex Ed25519 signature over the JCS of `object` without `sig` and `time`. The object
/// must be an object (`E_SCHEMA`) and its `computed_by` must be `<host>#<key id of key>`
/// (`E_KEY_UNKNOWN` otherwise). The engine will issue root objects with it.
#[cfg(feature = "sign")]
pub fn sign_object(object: &Value, key: &crate::SigningKey) -> RootResult<String> {
    if object.as_object().is_none() {
        return schema("the root object is an object");
    }
    let named = object.get("computed_by").and_then(Value::as_str).and_then(|c| c.split_once('#')).map(|(_, id)| id);
    if named != Some(key.key_id()) {
        return fail(Code::Spec(ErrorCode::KeyUnknown), "computed_by does not name this key");
    }
    Ok(to_hex(&key.sign_message(&body(object))))
}
