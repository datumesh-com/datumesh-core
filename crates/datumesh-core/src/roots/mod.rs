//! A verifier of result roots, draft 4.3.2
//! (`datumesh-result-roots/4.3.2`), behind the cargo feature `roots`.
//!
//! The draft is not part of SPEC. This module checks what a verifier checks: the typed values
//! and leaves (3, 4), the dense places (5), the plain and sum trees (6), the signed root object
//! (8), one cell's receipt (9.1), the whole manifest (9.7), the audits' checks and draws
//! (9.2 to 9.6) and the result's licence (8.4). Every function is pure: no network, no clock, no
//! global state, and none panics on any input. Inputs are parsed JSON ([`crate::json::Value`]).
//!
//! Sums are exact, in a fixed-width integer of 462 decimal digits written for the purpose (no
//! dependency), and at most 300 characters as canonical text (E9): a computed sum past that is
//! [`Code::RootSum`]. The errata E5 to E16 of 13 Dec 2026 are followed.

use core::fmt;

use crate::json::Value;
use crate::{Error, ErrorCode, Keys};

mod audit;
mod form;
#[cfg(feature = "sign")]
pub mod make;
mod num;
mod object;
mod tree;
mod value;
mod verify;

pub use audit::{
    check_dictionary_source, check_inputs, check_key_set, check_size_column, check_sums, draw_by_cell, draw_by_size,
    draw_by_value, draws_needed, AuditOptions, CellDraw, Drawn, KeySetClaim, SizeDraw,
};
pub use form::{check_dictionary, check_entry, check_group, check_job, check_output};
#[cfg(feature = "sign")]
pub use object::sign_object;
pub use object::{check_object, check_one_job, result_licence};
pub use tree::{mth, sum_node, walk_plain, walk_sum, SumTriple};
pub use value::{cell_leaf, dictionary_entry, encode_number_exact, encode_value, input_leaf};
pub use verify::{check_manifest, verify_receipt, PreparedHeld};

/// How many times a dictionary has been checked (5.2) in this process. For the tests of the
/// checked-once verifier only; compiled with the feature `test-switches`.
#[cfg(feature = "test-switches")]
#[doc(hidden)]
pub static DICTIONARY_CHECKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// The version string of the draft (8).
pub const VERSION: &str = "datumesh-result-roots/4.3.2";
/// The member of an input function's entry that claims the whole stored key set (5.4, 4.3.2).
/// The name is written here and nowhere else.
pub const WHOLE_KEY_SET_MEMBER: &str = "all_rows_traced";
/// The most entries a dictionary may state (5.6).
pub const LARGEST_DICTIONARY: u32 = 65_536;
/// The most bytes of JCS a dictionary may have (5.6).
pub const LARGEST_DICTIONARY_BYTES: usize = 1_048_576;

/// A code of a result-roots check: SPEC's own, or one of section 13's `E_ROOT_*` codes. The
/// `E_ROOT_*` codes are this draft's, not SPEC 10.2's, so they are not in [`ErrorCode`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Code {
    /// A code of SPEC 10.2 (`E_CANON_*`, `E_SCHEMA`, `E_TIME_ORDER`, `E_KEY_UNKNOWN`, ...).
    Spec(ErrorCode),
    /// `E_ROOT_TIME`: the time rule of 8.2 step 5.
    RootTime,
    /// `E_ROOT_MANIFEST`: a form, a count or a tie of the manifest, the job or the entries.
    RootManifest,
    /// `E_ROOT_PLACE`: a key with no place in the function.
    RootPlace,
    /// `E_ROOT_DICT`: a dictionary that breaks 5.2 or 5.6.
    RootDict,
    /// `E_ROOT_PATH`: a path or a receipt that does not reach its root.
    RootPath,
    /// `E_ROOT_SUM`: a sum that is wrong, wider than the type, or with `A < |S|`.
    RootSum,
    /// `E_ROOT_INPUT`: an input that is not the entry's, or is after the result's `asof`.
    RootInput,
    /// `E_ROOT_JOB`: two roots of one host for one job.
    RootJob,
    /// `E_ROOT_LICENCE`: no licence for the result (8.4).
    RootLicence,
}

impl Code {
    /// The nine `E_ROOT_*` codes, in the order of section 13.
    pub const ROOT: &'static [Code] = &[
        Code::RootTime,
        Code::RootManifest,
        Code::RootPlace,
        Code::RootDict,
        Code::RootPath,
        Code::RootSum,
        Code::RootInput,
        Code::RootJob,
        Code::RootLicence,
    ];

    /// The code as written: `"E_ROOT_MANIFEST"`, or SPEC's text.
    pub const fn as_str(self) -> &'static str {
        match self {
            Code::Spec(c) => c.as_str(),
            Code::RootTime => "E_ROOT_TIME",
            Code::RootManifest => "E_ROOT_MANIFEST",
            Code::RootPlace => "E_ROOT_PLACE",
            Code::RootDict => "E_ROOT_DICT",
            Code::RootPath => "E_ROOT_PATH",
            Code::RootSum => "E_ROOT_SUM",
            Code::RootInput => "E_ROOT_INPUT",
            Code::RootJob => "E_ROOT_JOB",
            Code::RootLicence => "E_ROOT_LICENCE",
        }
    }

    /// A code by its text: any `E_ROOT_*` code, or any [`ErrorCode::from_code`] text.
    pub fn from_code(text: &str) -> Option<Code> {
        Code::ROOT.iter().copied().find(|c| c.as_str() == text).or_else(|| ErrorCode::from_code(text).map(Code::Spec))
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A failure: its code, the JSON path where it was found (empty when there is none) and a detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootError {
    code: Code,
    path: String,
    detail: String,
    cause: Option<Code>,
}

impl RootError {
    pub(crate) fn new(code: Code, path: impl Into<String>, detail: impl Into<String>) -> RootError {
        RootError { code, path: path.into(), detail: detail.into(), cause: None }
    }

    /// The same failure with the SPEC code that caused it (E7).
    pub(crate) fn caused_by(mut self, cause: Code) -> RootError {
        self.cause = Some(cause);
        self
    }

    /// The SPEC 10.1 code under [`Code::RootInput`] when an input's receipt fails (E7); `None`
    /// for every other failure.
    pub fn cause(&self) -> Option<Code> {
        self.cause
    }

    /// The cause as text, as a vector's `cause` is written.
    pub fn cause_str(&self) -> Option<&'static str> {
        self.cause.map(Code::as_str)
    }

    /// The code.
    pub fn code(&self) -> Code {
        self.code
    }

    /// The code as text, as a vector's `code` is written.
    pub fn code_str(&self) -> &'static str {
        self.code.as_str()
    }

    /// Where the failure was found: `$` is the whole input, `$.a.b[0]` a member; empty when the
    /// check has no path.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// A human-readable explanation. Not stable; do not match on it.
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl From<Error> for RootError {
    fn from(e: Error) -> RootError {
        RootError {
            code: Code::Spec(e.code()),
            path: e.path().to_string(),
            detail: e.detail().to_string(),
            cause: None,
        }
    }
}

impl fmt::Display for RootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            write!(f, "{}: {}", self.code, self.detail)
        } else {
            write!(f, "{} at {}: {}", self.code, self.path, self.detail)
        }
    }
}

impl std::error::Error for RootError {}

/// The result of a check of this module.
pub type RootResult<T> = core::result::Result<T, RootError>;

/// Fails with `code` and a detail.
pub(crate) fn fail<T>(code: Code, detail: impl Into<String>) -> RootResult<T> {
    Err(RootError::new(code, "", detail))
}

/// What a verifier holds: the root object, the job, the key documents, and the dictionaries its
/// entries name (9.1).
#[derive(Clone, Copy, Debug)]
pub struct Held<'a> {
    pub(crate) object: &'a Value,
    pub(crate) job: &'a Value,
    pub(crate) keys: &'a Keys,
    pub(crate) dictionaries: Option<&'a Value>,
}

impl<'a> Held<'a> {
    /// A verifier that holds the root object, the job and the keys, and no dictionary.
    pub fn new(object: &'a Value, job: &'a Value, keys: &'a Keys) -> Held<'a> {
        Held { object, job, keys, dictionaries: None }
    }

    /// Adds the dictionaries, `{"<root hex>": [[v, ...], ...], ...}` as the vectors give them.
    pub fn with_dictionaries(self, dictionaries: &'a Value) -> Held<'a> {
        Held { dictionaries: Some(dictionaries), ..self }
    }
}

impl<'a> Held<'a> {
    /// Runs once the checks that do not depend on a receipt: the object and the job (9.1
    /// steps 0 and 1). The prepared value then verifies any number of receipts with the same
    /// results as [`verify_receipt`]. Each dictionary is checked (5.2) the first time a receipt
    /// names it, with the types that receipt's entry gives, and the result is kept.
    pub fn prepare(self) -> RootResult<PreparedHeld<'a>> {
        verify::prepare(self)
    }
}
