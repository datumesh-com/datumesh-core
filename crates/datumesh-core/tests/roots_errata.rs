//! Features `roots` and `sign`: the errata (draft 4.3 holds them in its text and vectors; these tests build
//! the inputs the vectors do not cover) of draft 4.1.1 that change a check (E1, E2, and E5 to
//! E16 from the planner's ruling 2026-12-13-02) and the M8 rule, which no vector covers
//! (`CONTRACT-roots-verifier.md` sections 4 and 6). The cases are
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
#[path = "roots/rebuilt.rs"]
mod rebuilt;

#[cfg(feature = "sign")]
#[path = "roots/errata.rs"]
mod errata;

#[cfg(feature = "sign")]
#[path = "roots/errata_e5_e16.rs"]
mod errata_e5_e16;

#[cfg(feature = "sign")]
#[path = "roots/draft_4_3.rs"]
mod draft_4_3;

#[cfg(feature = "sign")]
#[path = "roots/prepared_timing.rs"]
mod prepared_timing;
