//! Features `roots` and `sign`: the errata of draft 4.1.1 that change a check (E1, E2) and the
//! M8 rule, which no vector covers (`CONTRACT-roots-verifier.md` section 4). The cases are
//! built here: `result/example` is changed, its hashes rebuilt with the support tree (checked
//! against the vectors by `roots_harness.rs`), and its root object signed again with a test key
//! by `roots::sign_object`. E3 and E4 are wording only and have no test.
//!
//! Run with `--features roots,sign`. Written before the module exists.
#![cfg(feature = "roots")]

#[cfg(not(feature = "sign"))]
compile_error!("the errata tests sign root objects again: run them with --features roots,sign");

#[path = "roots/support.rs"]
mod support;

#[cfg(feature = "sign")]
#[path = "roots/errata.rs"]
mod errata;
