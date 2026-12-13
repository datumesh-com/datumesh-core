//! Signing receipts (feature `sign`): [`SigningKey`] and [`ReceiptBuilder`].
//!
//! Ed25519 is RFC 8032 pure Ed25519, deterministic, built on the crate's existing
//! `curve25519-dalek` and `sha2`. The seed is not zeroised when a key is dropped (that would
//! need another dependency); keep keys in memory only as long as needed.

use core::fmt;

use crate::crypto::{key_id, SecretKey};
use crate::error::{err, ErrorCode, Result};
use crate::json::Value;
use crate::lexical::to_hex;
use crate::model::{args_to_value, Args, Cell, Scalar};
use crate::receipt::{Receipt, Source, Withdrawal};

/// An Ed25519 signing key, from its 32-byte seed (RFC 8032 5.1.5).
///
/// `Debug` shows the key id, never the seed.
#[derive(Clone)]
pub struct SigningKey {
    secret: SecretKey,
    key_id: String,
}

impl SigningKey {
    /// The key whose seed is `seed`.
    pub fn from_seed(seed: &[u8; 32]) -> SigningKey {
        let secret = SecretKey::from_seed(seed);
        let key_id = key_id(&secret.public);
        SigningKey { secret, key_id }
    }

    /// The 32-byte public key, as a key document's `public` holds it in hex (9.2).
    pub fn public_key(&self) -> [u8; 32] {
        self.secret.public
    }

    /// The key id (9.1): the first 16 hex digits of SHA-256 over the public key.
    pub fn key_id(&self) -> &str {
        &self.key_id
    }

    /// The raw Ed25519 signature over `message` (RFC 8032), for the result-roots module, which
    /// signs a root object's JCS text.
    #[cfg(feature = "roots")]
    pub(crate) fn sign_message(&self, message: &[u8]) -> [u8; 64] {
        self.secret.sign(message)
    }
}

impl fmt::Debug for SigningKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SigningKey").field("key_id", &self.key_id).finish_non_exhaustive()
    }
}

/// The members of a receipt before it is signed; [`sign`](Self::sign) is the only way to
/// turn it into a [`Receipt`].
///
/// Every member of 8.1 has a setter except `proto` (always `datumesh/1`), `type` (the
/// value's type), `sig` (made by `sign`) and `computed_by`: that one is derived, as
/// `<signer host>#<key id of the signing key>`, so a receipt naming another key than the
/// one that signed it cannot be built. `inputs` defaults to empty (a stored cell); every
/// other member must be set.
///
/// Nothing is repaired: `sign` checks the members exactly as [`Receipt::from_json`] checks a
/// parsed receipt (steps 2-4 of 10.1) and returns the error it would report.
#[derive(Clone, Debug, Default)]
pub struct ReceiptBuilder {
    cell: Option<Cell>,
    value: Option<Scalar>,
    valid: Option<Args>,
    asof: Option<String>,
    tx: Option<String>,
    issued: Option<String>,
    publisher: Option<String>,
    signer_host: Option<String>,
    inputs: Vec<String>,
    licence: Option<String>,
    summary: Option<String>,
    source: Option<Source>,
    withdrawn: Option<String>,
}

impl ReceiptBuilder {
    /// A builder with no members set.
    pub fn new() -> ReceiptBuilder {
        ReceiptBuilder::default()
    }

    /// The cell answered (no slices).
    pub fn cell(mut self, cell: Cell) -> Self {
        self.cell = Some(cell);
        self
    }

    /// The value; also sets `type`.
    pub fn value(mut self, value: Scalar) -> Self {
        self.value = Some(value);
        self
    }

    /// The valid-time arguments, echoed from the cell's arguments (`{}` if none).
    pub fn valid(mut self, valid: Args) -> Self {
        self.valid = Some(valid);
        self
    }

    /// The transaction time answered as of.
    pub fn asof(mut self, asof: impl Into<String>) -> Self {
        self.asof = Some(asof.into());
        self
    }

    /// When the value was recorded.
    pub fn tx(mut self, tx: impl Into<String>) -> Self {
        self.tx = Some(tx.into());
        self
    }

    /// When the receipt is signed.
    pub fn issued(mut self, issued: impl Into<String>) -> Self {
        self.issued = Some(issued.into());
        self
    }

    /// The namespace that owns the function; must equal the cell's `ns`.
    pub fn publisher(mut self, publisher: impl Into<String>) -> Self {
        self.publisher = Some(publisher.into());
        self
    }

    /// The host publishing the signing key: `computed_by` is `<host>#<key id>`.
    pub fn signer_host(mut self, host: impl Into<String>) -> Self {
        self.signer_host = Some(host.into());
        self
    }

    /// The inputs entries, receipt hashes and slice entries (`slice:<slice id>:<members
    /// hash>`, see [`crate::Manifest::entry`]); must be strictly ascending.
    pub fn inputs<I, S>(mut self, inputs: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.inputs = inputs.into_iter().map(Into::into).collect();
        self
    }

    /// An SPDX identifier or an https URL.
    pub fn licence(mut self, licence: impl Into<String>) -> Self {
        self.licence = Some(licence.into());
        self
    }

    /// One human sentence saying what the value is.
    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// The `source` member (8.1, `spec-0.6.0`): where the value was taken from. Only with no
    /// inputs; `sign` refuses it otherwise (`E_SCHEMA`).
    pub fn source(mut self, source: Source) -> Self {
        self.source = Some(source);
        self
    }

    /// `withdrawn` (8.1, `spec-0.7.0`, R1): the reason the cell is withdrawn, the null version of
    /// the cell. Only [`sign_withdrawal`](Self::sign_withdrawal) signs it; [`sign`](Self::sign)
    /// refuses a builder that has it. It replaces `value`.
    pub fn withdrawn(mut self, reason: &str) -> Self {
        self.withdrawn = Some(reason.into());
        self
    }

    /// Checks the members as [`Receipt::from_json`] does, then signs the payload (8.3) with
    /// `key`. The receipt's `computed_by` is `<signer host>#<key.key_id()>`.
    ///
    /// Errors: `E_SCHEMA` for a member not set (path `$`), otherwise the code and path
    /// `from_json` reports for the same members. A builder with `withdrawn` is `E_SCHEMA`: it
    /// signs with [`sign_withdrawal`](Self::sign_withdrawal).
    pub fn sign(&self, key: &SigningKey) -> Result<Receipt> {
        if self.withdrawn.is_some() {
            return err(ErrorCode::Schema, "$", "a withdrawal is signed by sign_withdrawal, not sign");
        }
        let s = |x: &Option<String>| x.as_ref().map(|t| Value::String(t.clone()));
        let computed_by = self.signer_host.as_ref().map(|h| Value::String(format!("{h}#{}", key.key_id())));
        let (ty, value) = match &self.value {
            Some(v) => {
                let raw = match v {
                    Scalar::Boolean(b) => Value::Bool(*b),
                    other => Value::String(other.lexical().to_string()),
                };
                (Some(Value::String(v.ty().as_str().into())), Some(raw))
            }
            None => (None, None),
        };
        // Any well-formed placeholder: `sig` is not part of the payload.
        let placeholder = "0".repeat(128);
        let members: Vec<(&str, Option<Value>)> = vec![
            ("asof", s(&self.asof)),
            ("cell", self.cell.as_ref().map(Cell::to_value)),
            ("computed_by", computed_by),
            ("inputs", Some(Value::Array(self.inputs.iter().map(|h| Value::String(h.clone())).collect()))),
            ("issued", s(&self.issued)),
            ("licence", s(&self.licence)),
            ("proto", Some(Value::String("datumesh/1".into()))),
            ("publisher", s(&self.publisher)),
            ("sig", Some(Value::String(placeholder))),
            ("source", self.source.as_ref().map(Source::to_value)),
            ("summary", s(&self.summary)),
            ("tx", s(&self.tx)),
            ("type", ty),
            ("valid", self.valid.as_ref().map(args_to_value)),
            ("value", value),
        ];
        let object = members.into_iter().filter_map(|(k, v)| v.map(|v| (k.to_string(), v))).collect();
        let unsigned = Receipt::from_value(&Value::Object(object))?;
        let sig = key.secret.sign(unsigned.payload());
        Ok(unsigned.with_sig(to_hex(&sig)))
    }

    /// Checks the members as [`Withdrawal::from_json`] does, then signs the payload (8.3) with
    /// `key`. The withdrawal's `computed_by` is `<signer host>#<key.key_id()>`.
    ///
    /// The builder is a withdrawal's: `withdrawn` is set, `value` is not (`E_SCHEMA`), and `inputs`
    /// is empty (`E_SCHEMA`, a stored cell's only). Every other member is as for [`sign`](Self::sign):
    /// an unset one is `E_SCHEMA`, and a publisher or time order that breaks 10.1 steps 4 is its
    /// code. The reason follows the summary rules (`E_SCHEMA` when empty, `E_CANON_STRING` or
    /// `E_CANON_LIMIT` otherwise).
    pub fn sign_withdrawal(&self, key: &SigningKey) -> Result<Withdrawal> {
        let Some(reason) = &self.withdrawn else {
            return err(ErrorCode::Schema, "$.withdrawn", "sign_withdrawal needs withdrawn");
        };
        if self.value.is_some() {
            return err(ErrorCode::Schema, "$.value", "a withdrawal has no value");
        }
        if !self.inputs.is_empty() {
            return err(ErrorCode::Schema, "$.inputs", "a withdrawal is a stored cell's: inputs is empty");
        }
        let s = |x: &Option<String>| x.as_ref().map(|t| Value::String(t.clone()));
        let members = |sig: String| -> Value {
            let computed_by = self.signer_host.as_ref().map(|h| Value::String(format!("{h}#{}", key.key_id())));
            let list: Vec<(&str, Option<Value>)> = vec![
                ("asof", s(&self.asof)),
                ("cell", self.cell.as_ref().map(Cell::to_value)),
                ("computed_by", computed_by),
                ("inputs", Some(Value::Array(Vec::new()))),
                ("issued", s(&self.issued)),
                ("licence", s(&self.licence)),
                ("proto", Some(Value::String("datumesh/1".into()))),
                ("publisher", s(&self.publisher)),
                ("sig", Some(Value::String(sig))),
                ("source", self.source.as_ref().map(Source::to_value)),
                ("summary", s(&self.summary)),
                ("tx", s(&self.tx)),
                ("valid", self.valid.as_ref().map(args_to_value)),
                ("withdrawn", Some(Value::String(reason.clone()))),
            ];
            Value::Object(list.into_iter().filter_map(|(k, v)| v.map(|v| (k.to_string(), v))).collect())
        };
        // Pass one: the payload, which does not cover `sig`; pass two: the signed withdrawal.
        let unsigned = Withdrawal::from_value(&members("0".repeat(128)))?;
        let sig = key.secret.sign(unsigned.payload());
        Withdrawal::from_value(&members(to_hex(&sig)))
    }
}
