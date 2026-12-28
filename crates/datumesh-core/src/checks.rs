//! The checks beside a figure (5.5, 16.10; provisional): the member `checks` of an envelope.

use core::borrow::Borrow;

use crate::envelope::{env_err, integer_member};
use crate::error::{ErrorCode, Result};
use crate::json::{self, utf16_cmp, Value};
use crate::lexical::limits;
use crate::schema;

/// The `status` of [`Checks`] (5.5): the worst word that occurs. Ordered from best to worst. Provisional.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CheckStatus {
    /// `no_check`: no check stands on the figure's way.
    NoCheck,
    /// `agreed`: every check agrees.
    Agreed,
    /// `explained`: some differ, and somebody has said why.
    Explained,
    /// `not_checked`: a check gave none of the three words, or not everything was looked at.
    NotChecked,
    /// `not_agreed`: a check differs, and nobody has said why.
    NotAgreed,
}

impl CheckStatus {
    /// Every status, from best to worst. Provisional.
    pub const ALL: &'static [CheckStatus] = &[
        CheckStatus::NoCheck,
        CheckStatus::Agreed,
        CheckStatus::Explained,
        CheckStatus::NotChecked,
        CheckStatus::NotAgreed,
    ];

    /// The status as written in JSON. Provisional.
    pub const fn as_str(self) -> &'static str {
        match self {
            CheckStatus::NoCheck => "no_check",
            CheckStatus::Agreed => "agreed",
            CheckStatus::Explained => "explained",
            CheckStatus::NotChecked => "not_checked",
            CheckStatus::NotAgreed => "not_agreed",
        }
    }

    /// The status of its JSON name; `None` for anything else (case included). Provisional.
    pub fn from_name(text: &str) -> Option<CheckStatus> {
        CheckStatus::ALL.iter().copied().find(|s| s.as_str() == text)
    }
}

impl core::fmt::Display for CheckStatus {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What the checks on a figure's way say (5.5, 16.10): how many say each word, and which do not agree. It is the
/// mesh's statement beside a value, never signed. Start from [`Checks::default`], which says `no_check`.
/// Provisional.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Checks {
    /// How many answer `agreed`.
    pub agreed: u64,
    /// How many answer `explained`.
    pub explained: u64,
    /// How many answer `not_agreed`.
    pub not_agreed: u64,
    /// How many answer anything else, or nothing.
    pub not_checked: u64,
    /// The canonical calls of the first checks that do not agree, in the form of [`crate::Resolved::call`]: at most
    /// [`Checks::FIRST`], strictly ascending in JCS order (6.2); empty exactly when none does.
    pub first_not_agreed: Vec<String>,
    /// Whether not everything on the way was looked at.
    pub unfinished: bool,
}

impl Checks {
    /// At most so many calls stand in [`first_not_agreed`](Checks::first_not_agreed). Provisional.
    pub const FIRST: usize = 10;

    /// The worst word that occurs, worked out from the counts; `no_check` when there is none. When not everything
    /// was looked at it is at best `not_checked`. Provisional.
    pub fn status(&self) -> CheckStatus {
        if self.not_agreed > 0 {
            CheckStatus::NotAgreed
        } else if self.not_checked > 0 || self.unfinished {
            CheckStatus::NotChecked
        } else if self.explained > 0 {
            CheckStatus::Explained
        } else if self.agreed > 0 {
            CheckStatus::Agreed
        } else {
            CheckStatus::NoCheck
        }
    }

    /// Adds what is said elsewhere, another mesh's answer for a cell of its own (16.10): its counts, its first
    /// calls and its `unfinished`. Provisional.
    pub fn add(&mut self, other: impl Borrow<Checks>) {
        let other: &Checks = other.borrow();
        // A count is an integer of 5.5, so it stays at the largest one.
        let sum = |a: u64, b: u64| a.saturating_add(b).min(limits::BLOB_LENGTH);
        self.agreed = sum(self.agreed, other.agreed);
        self.explained = sum(self.explained, other.explained);
        self.not_agreed = sum(self.not_agreed, other.not_agreed);
        self.not_checked = sum(self.not_checked, other.not_checked);
        self.unfinished |= other.unfinished;
        for call in &other.first_not_agreed {
            if let Err(at) = self.first_not_agreed.binary_search_by(|have| utf16_cmp(have, call)) {
                if at < Checks::FIRST {
                    self.first_not_agreed.insert(at, call.clone());
                    self.first_not_agreed.truncate(Checks::FIRST);
                }
            }
        }
    }

    /// The JSON form of the member. Provisional.
    pub fn to_value(&self) -> Value {
        let n = |x: u64| json::parse(x.to_string().as_bytes()).unwrap_or(Value::Null);
        let mut m: Vec<(String, Value)> = vec![
            ("agreed".into(), n(self.agreed)),
            ("explained".into(), n(self.explained)),
            ("not_agreed".into(), n(self.not_agreed)),
            ("not_checked".into(), n(self.not_checked)),
            ("status".into(), Value::String(self.status().as_str().into())),
        ];
        if !self.first_not_agreed.is_empty() {
            let calls = self.first_not_agreed.iter().map(|c| Value::String(c.clone())).collect();
            m.push(("first_not_agreed".into(), Value::Array(calls)));
        }
        if self.unfinished {
            m.push(("unfinished".into(), Value::Bool(true)));
        }
        Value::Object(m)
    }

    /// Reads the member and checks its form (5.5): `E_ENVELOPE` for any other. What it says is the mesh's.
    /// Provisional.
    pub fn from_value(v: &Value) -> Result<Checks> {
        let m = schema::object_or(v, "$.checks", ErrorCode::Envelope, "checks")?;
        schema::exact(
            m,
            &["agreed", "explained", "not_agreed", "not_checked", "status"],
            &["first_not_agreed", "unfinished"],
            "$.checks",
            ErrorCode::Envelope,
        )?;
        let count = |name: &str| integer_member(schema::get(m, name), &format!("$.checks.{name}"));
        let mut out = Checks {
            agreed: count("agreed")?,
            explained: count("explained")?,
            not_agreed: count("not_agreed")?,
            not_checked: count("not_checked")?,
            ..Checks::default()
        };
        if let Some(u) = schema::opt(m, "unfinished") {
            if !matches!(u, Value::Bool(true)) {
                return env_err("$.checks.unfinished", "unfinished is true when present");
            }
            out.unfinished = true;
        }
        if schema::get(m, "status").as_str() != Some(out.status().as_str()) {
            return env_err("$.checks.status", "status is the worst word that occurs");
        }
        if let Some(calls) = schema::opt(m, "first_not_agreed") {
            let Value::Array(calls) = calls else {
                return env_err("$.checks.first_not_agreed", "first_not_agreed is an array of calls");
            };
            for call in calls {
                match call {
                    Value::String(c) if !c.is_empty() => out.first_not_agreed.push(c.clone()),
                    _ => return env_err("$.checks.first_not_agreed", "a call is a non-empty string"),
                }
            }
            if out.first_not_agreed.is_empty() {
                return env_err("$.checks.first_not_agreed", "first_not_agreed is absent when every check agrees");
            }
        }
        out.check_first()?;
        Ok(out)
    }

    /// The calls against the count: present exactly when a check does not agree, no more than do not agree and than
    /// [`Checks::FIRST`], strictly ascending.
    pub(crate) fn check_first(&self) -> Result<()> {
        let at = "$.checks.first_not_agreed";
        let calls = &self.first_not_agreed;
        if calls.is_empty() != (self.not_agreed == 0) {
            return env_err(at, "first_not_agreed is present exactly when a check does not agree");
        }
        if calls.len() > Checks::FIRST || calls.len() as u64 > self.not_agreed {
            return env_err(at, "first_not_agreed is 1 to 10 calls, no more than do not agree");
        }
        if calls.windows(2).any(|w| utf16_cmp(&w[0], &w[1]).is_ge()) {
            return env_err(at, "entries are strictly ascending");
        }
        Ok(())
    }
}
