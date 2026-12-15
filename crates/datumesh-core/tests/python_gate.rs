//! The `python` cargo feature gates `python` function descriptors at the parse path,
//! `FunctionDescriptor::from_json` (and `from_value`).
//!
//! * Feature off (the default): a descriptor whose `code.lang` is `python` is refused as `E_SCHEMA`, with a
//!   well-formed `code.sandbox_checksum` and without one, and the detail says `this build does not take Python
//!   functions`. A released host must not store a python function it can never run.
//! * Feature on: as before the gate: python with a well-formed `sha256:<64 lowercase hex>` checksum is accepted;
//!   python without a checksum is `E_SCHEMA` at `$.code.sandbox_checksum`.
//! * Either way: a formula and a stored function parse exactly as before.
//!
//! Written before the implementation: the feature-off tests fail until the gate exists, and the feature-on tests
//! do not compile with `--features python` until the feature is declared.

use datumesh_core::FunctionDescriptor;

const CHECKSUM: &str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// A descriptor with this `code` object, no inputs and a number result.
fn descriptor(code: &str) -> String {
    format!(r#"{{"code":{code},"inputs":[],"signature":{{"args":{{}},"returns":{{"type":"number","unit":"1"}}}}}}"#)
}

fn python_with_checksum() -> String {
    descriptor(&format!(r#"{{"body":"def f():\n    return 1\n","lang":"python","sandbox_checksum":"{CHECKSUM}"}}"#))
}

fn python_without_checksum() -> String {
    descriptor(r#"{"body":"def f():\n    return 1\n","lang":"python"}"#)
}

fn formula() -> String {
    descriptor(r#"{"body":"1\n","lang":"formula"}"#)
}

fn stored() -> String {
    descriptor(r#"{"body":"","lang":"stored"}"#)
}

#[cfg(not(feature = "python"))]
mod feature_off {
    use super::*;
    use datumesh_core::ErrorCode;

    fn assert_refused(text: &str) {
        let e = FunctionDescriptor::from_json(text.as_bytes()).expect_err("a python function is refused");
        assert_eq!(e.code_str(), "E_SCHEMA");
        assert_eq!(e.code(), ErrorCode::Schema);
        assert!(e.detail().contains("this build does not take Python functions"), "detail was: {}", e.detail());
    }

    #[test]
    fn python_with_a_well_formed_sandbox_checksum_is_refused_as_e_schema() {
        assert_refused(&python_with_checksum());
    }

    #[test]
    fn python_without_a_sandbox_checksum_is_refused_as_e_schema() {
        assert_refused(&python_without_checksum());
    }

    #[test]
    fn python_from_value_is_refused_too() {
        let v = datumesh_core::json::parse(python_with_checksum().as_bytes()).unwrap();
        let e = FunctionDescriptor::from_value(&v).expect_err("a python function is refused");
        assert_eq!(e.code_str(), "E_SCHEMA");
        assert!(e.detail().contains("this build does not take Python functions"), "detail was: {}", e.detail());
    }
}

#[cfg(feature = "python")]
mod feature_on {
    use super::*;

    #[test]
    fn python_with_a_well_formed_sandbox_checksum_is_accepted() {
        let d = FunctionDescriptor::from_json(python_with_checksum().as_bytes()).expect("accepted");
        assert_eq!(d.sandbox_checksum.as_deref(), Some(CHECKSUM));
    }

    #[test]
    fn python_without_a_sandbox_checksum_is_e_schema_at_the_checksum_path() {
        let e = FunctionDescriptor::from_json(python_without_checksum().as_bytes()).expect_err("refused");
        assert_eq!(e.code_str(), "E_SCHEMA");
        assert_eq!(e.path(), "$.code.sandbox_checksum");
    }

    #[test]
    fn python_with_a_malformed_sandbox_checksum_is_e_schema_at_the_checksum_path() {
        let text = python_with_checksum().replace("sha256:0123", "sha256:ABCD");
        let e = FunctionDescriptor::from_json(text.as_bytes()).expect_err("refused");
        assert_eq!(e.code_str(), "E_SCHEMA");
        assert_eq!(e.path(), "$.code.sandbox_checksum");
    }
}

#[test]
fn a_formula_parses_whatever_the_features() {
    let d = FunctionDescriptor::from_json(formula().as_bytes()).expect("a formula parses");
    assert_eq!(d.sandbox_checksum, None);
    assert_eq!(FunctionDescriptor::from_value(&d.to_value()).unwrap(), d);
}

#[test]
fn a_stored_function_parses_whatever_the_features() {
    let d = FunctionDescriptor::from_json(stored().as_bytes()).expect("a stored function parses");
    assert_eq!(d.sandbox_checksum, None);
    assert_eq!(FunctionDescriptor::from_value(&d.to_value()).unwrap(), d);
}

#[test]
fn a_sandbox_checksum_on_a_non_python_function_is_still_e_schema_at_its_path() {
    let text = descriptor(&format!(r#"{{"body":"","lang":"stored","sandbox_checksum":"{CHECKSUM}"}}"#));
    let e = FunctionDescriptor::from_json(text.as_bytes()).expect_err("refused");
    assert_eq!(e.code_str(), "E_SCHEMA");
    assert_eq!(e.path(), "$.code.sandbox_checksum");
}
