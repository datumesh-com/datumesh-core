//! Typed values and their one encoding (3), the leaves (4) and a dictionary's entries (5.2).

use super::num::{minimal_twos, Dec, NumErr};
use super::{fail, Code, RootResult};
use crate::json::Value;
use crate::lexical::{self, limits};
use crate::{sha256, ErrorCode};

/// The nine types of SPEC 3.
pub(super) const TYPES: [&str; 9] =
    ["number", "string", "boolean", "date", "instant", "blob", "integer", "year", "month"];

fn spec<T>(code: ErrorCode, detail: &str) -> RootResult<T> {
    fail(Code::Spec(code), detail)
}

/// Section 3's lexical check of a value of type `ty`, with SPEC's codes.
pub(super) fn check_value(ty: &str, v: &Value) -> RootResult<()> {
    if !TYPES.contains(&ty) {
        return spec(ErrorCode::CanonType, "not one of the nine types");
    }
    if ty == "boolean" {
        return match v {
            Value::Bool(_) => Ok(()),
            _ => spec(ErrorCode::CanonType, "a boolean is the JSON true or false"),
        };
    }
    let Value::String(s) = v else {
        return spec(ErrorCode::CanonType, "a value of this type is a JSON string");
    };
    match ty {
        "number" => lexical::check_number(s, "$"),
        "string" => lexical::check_string(s, "$"),
        "date" => lexical::check_date(s, "$"),
        "instant" => lexical::check_instant(s, "$"),
        "blob" => lexical::check_blob(s, "$"),
        "integer" => lexical::check_integer(s, "$"),
        "year" => lexical::check_year(s, "$"),
        _ => lexical::check_month(s, "$"),
    }
    .map_err(Into::into)
}

/// Days since 1970-01-01 of a checked `YYYY-MM-DD`, proleptic Gregorian.
pub(super) fn date_days(s: &str) -> i64 {
    let n = |a: usize, b: usize| s[a..b].parse::<i64>().unwrap_or(0);
    let (mut y, m, d) = (n(0, 4), n(5, 7), n(8, 10));
    if m <= 2 {
        y -= 1;
    }
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The year and month of a checked `YYYY-MM` as months since year 0.
pub(super) fn month_index(s: &str) -> i64 {
    let n = |a: usize, b: usize| s[a..b].parse::<i64>().unwrap_or(0);
    n(0, 4) * 12 + n(5, 7)
}

fn instant_micros(s: &str) -> i64 {
    let n = |a: usize, b: usize| s[a..b].parse::<i64>().unwrap_or(0);
    let day = date_days(&s[..10]);
    ((day * 24 + n(11, 13)) * 60 + n(14, 16)) * 60 * 1_000_000 + n(17, 19) * 1_000_000 + n(20, 26)
}

fn num_err(e: NumErr) -> super::RootError {
    match e {
        NumErr::Grammar => super::RootError::new(Code::Spec(ErrorCode::CanonNumber), "", "not a canonical number"),
        NumErr::Wide => super::RootError::new(Code::RootSum, "", "wider than the sum type or exponent past i16le"),
    }
}

/// 3.1's `num(x)` of a canonical number with no length limit.
pub fn encode_number_exact(text: &str) -> RootResult<Vec<u8>> {
    Dec::parse(text).map_err(num_err)?.encode().map_err(num_err)
}

/// `0x09` or `0x0a` for a checked integer.
fn encode_integer(s: &str) -> RootResult<Vec<u8>> {
    let d = Dec::parse(s).map_err(num_err)?;
    let (neg, mag) = d.to_integer().ok_or_else(|| num_err(NumErr::Wide))?;
    let (n, bytes) = minimal_twos(neg, &mag);
    if n <= 8 {
        let mut out = vec![0x09];
        let mut b = bytes;
        let fill = if neg && !mag.is_zero() { 0xff } else { 0x00 };
        b.resize(8, fill);
        out.extend(b);
        Ok(out)
    } else {
        let mut out = vec![0x0a, n as u8];
        out.extend(bytes);
        Ok(out)
    }
}

/// Section 3: the lexical check of `value` as `ty` (SPEC's codes, limits included), then its one
/// encoding: a tag byte and its payload.
pub fn encode_value(ty: &str, value: &Value) -> RootResult<Vec<u8>> {
    check_value(ty, value)?;
    if let Value::Bool(b) = value {
        return Ok(vec![0x06, u8::from(*b)]);
    }
    let Value::String(s) = value else {
        return spec(ErrorCode::CanonType, "not a string");
    };
    Ok(match ty {
        "number" => return Dec::parse(s).map_err(num_err)?.encode().map_err(num_err),
        "string" => {
            let mut out = vec![0x03];
            out.extend((s.len() as u16).to_le_bytes());
            out.extend(s.as_bytes());
            out
        }
        "date" => {
            let mut out = vec![0x04];
            out.extend((date_days(s) as i32).to_le_bytes());
            out
        }
        "instant" => {
            let mut out = vec![0x05];
            out.extend(instant_micros(s).to_le_bytes());
            out
        }
        "blob" => {
            let mut parts = s.splitn(3, ':');
            let (digest, length, media) =
                (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
            let mut out = vec![0x07];
            for i in (0..digest.len()).step_by(2) {
                out.push(u8::from_str_radix(&digest[i..i + 2], 16).unwrap_or(0));
            }
            out.extend(length.parse::<u64>().unwrap_or(0).to_le_bytes());
            out.extend((media.len() as u16).to_le_bytes());
            out.extend(media.as_bytes());
            out
        }
        "integer" => return encode_integer(s),
        "year" => {
            let mut out = vec![0x0b];
            out.extend(s.parse::<u16>().unwrap_or(0).to_le_bytes());
            out
        }
        _ => {
            let mut out = vec![0x0c];
            out.extend(s[..4].parse::<u16>().unwrap_or(0).to_le_bytes());
            out.push(s[5..7].parse::<u8>().unwrap_or(0));
            out
        }
    })
}

/// A cell's number as an exact decimal (checked by SPEC's number rule first).
pub(super) fn cell_number(text: &str) -> RootResult<Dec> {
    lexical::check_number(text, "$")?;
    Dec::parse(text).map_err(num_err)
}

/// Any value that is a number or an integer, as an exact decimal.
pub(super) fn decimal_of(ty: &str, v: &Value) -> RootResult<Dec> {
    check_value(ty, v)?;
    match v {
        Value::String(s) => Dec::parse(s).map_err(num_err),
        _ => spec(ErrorCode::CanonType, "not a number"),
    }
}

/// A function entry's argument: `{"name", "type", "value"}`.
fn arg_parts(a: &Value) -> RootResult<(&str, &str, &Value)> {
    let ok = a.as_object().is_some_and(|m| m.len() == 3);
    match (ok, a.get("name").and_then(Value::as_str), a.get("type").and_then(Value::as_str), a.get("value")) {
        (true, Some(n), Some(t), Some(v)) => Ok((n, t, v)),
        _ => spec(ErrorCode::Schema, "an argument is {name, type, value}"),
    }
}

/// 4: a computed cell's leaf, `SHA-256(0x00 ‖ u16le len(F) ‖ F ‖ u8 k ‖ args ‖ value)`. `args` is
/// a list of `{"name", "type", "value"}`; the arguments go in ascending order of their names'
/// UTF-8 bytes.
pub fn cell_leaf(function: &str, args: &Value, ty: &str, value: &Value) -> RootResult<[u8; 32]> {
    lexical::check_function_name(function, "$")?;
    let Value::Array(list) = args else {
        return spec(ErrorCode::Schema, "args is a list");
    };
    if list.len() > limits::ARGS {
        return spec(ErrorCode::CanonLimit, "more than 32 arguments");
    }
    let mut parts = list.iter().map(arg_parts).collect::<RootResult<Vec<_>>>()?;
    parts.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    let mut b = vec![0x00];
    b.extend((function.len() as u16).to_le_bytes());
    b.extend(function.as_bytes());
    b.push(parts.len() as u8);
    let mut last: Option<&str> = None;
    for (name, aty, v) in parts {
        lexical::check_arg_name(name, "$")?;
        if last == Some(name) {
            return spec(ErrorCode::CanonArgDuplicate, "an argument named twice");
        }
        last = Some(name);
        b.push(name.len() as u8);
        b.extend(name.as_bytes());
        b.extend(encode_value(aty, v)?);
    }
    b.extend(encode_value(ty, value)?);
    Ok(sha256(&b))
}

/// 4: an input cell's leaf, `SHA-256(0x03 ‖ receipt_hash)`, over the 32 raw bytes of SPEC's
/// receipt hash.
pub fn input_leaf(receipt_hash: &[u8; 32]) -> [u8; 32] {
    let mut b = vec![0x03];
    b.extend(receipt_hash);
    sha256(&b)
}

/// 5.2: a dictionary entry's leaf, `SHA-256(0x04 ‖ u32le code ‖ u8 m ‖ value(key_1) ‖ ...)`.
/// `key` is a `(type, value)` per position.
pub fn dictionary_entry(code: u32, key: &[(&str, &Value)]) -> RootResult<[u8; 32]> {
    if key.is_empty() || key.len() > limits::ARGS {
        return fail(Code::RootManifest, "a dictionary key has 1 to 32 positions");
    }
    let mut b = vec![0x04];
    b.extend(code.to_le_bytes());
    b.push(key.len() as u8);
    for (ty, v) in key {
        b.extend(encode_value(ty, v)?);
    }
    Ok(sha256(&b))
}
