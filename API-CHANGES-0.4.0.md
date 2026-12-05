# Public API changes, datumesh-core 0.3.15 to 0.4.0

Written from the source diff, not generated. **Breaking for exhaustive matches**: `Type` and `Scalar` gain variants, and
both are now `#[non_exhaustive]` (so a later type is an addition). `public-api.txt` and `public-api-all-features.txt` are
**not regenerated** in this release: the nightly rustdoc-json tool is not on this VM. They must be regenerated before
release; their diff is the list below.

| Item | What |
|---|---|
| `Type` | `#[non_exhaustive]`. Variants `Integer`, `Year`, `Month` (3.8, 3.9). `Type::from_name` and `as_str` know `integer`, `year`, `month`. `may_be_valid_time` is true for `Year` and `Month`. |
| `Scalar` | `#[non_exhaustive]`. Variants `Integer(String)`, `Year(String)`, `Month(String)`; `ty()` and `lexical()` cover them. |
| `ErrorCode` | Variants `CanonInteger` (`E_CANON_INTEGER`), `CanonYear` (`E_CANON_YEAR`), `CanonMonth` (`E_CANON_MONTH`), after `KeyNotHeld`. `ErrorCode::ALL` is 71 long. |
| `lexical::check_integer`, `check_year`, `check_month` | Lexical checks of 3.8 and 3.9, `Result<()>`. |
| `lexical::is_literal_unit` | Now covers all 727 literal units of `units.md`. |
| `tables` (crate-private) | Regenerated: `SI`, `TONNE`, `TIME`, `FIXED` added beside `CURRENCIES`, `PHYSICAL`, `RATIOS`. |

Behaviour changes, not API: the descriptor, slice, URI and receipt checks accept `integer`, `year` and `month` (valid time,
the asof default, literal defaults, range extents and range objects). A bad_request may carry the three new codes.
