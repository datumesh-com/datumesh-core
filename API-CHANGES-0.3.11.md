# Public API changes, datumesh-core 0.3.10 to 0.3.11

Generated with `cargo public-api -p datumesh-core diff 0.3.10` and `cargo public-api -p datumesh-core --all-features diff 0.3.10`
(cargo-public-api 0.52.0, in the `datumesh-core-nightly-tools` image). **No item was added, removed or changed**
in either diff. The two snapshot files `public-api.txt` and `public-api-all-features.txt` are unchanged.

The `RateSide` enum is not `#[non_exhaustive]`, so a `shares` per side is not a new variant: it is held as
`RateSide::Currency("shares")`, and the variant's documentation says so. A new variant would have been a breaking
change for exhaustive matches. `LicenceReason`, `Declaration` and `Inheritance` are unchanged, and the
`public:` licence needs no new reason.

## Default features and all features

```
Removed items from the public API
=================================
(none)

Changed items in the public API
===============================
(none)

Added items to the public API
=============================
(none)
```
