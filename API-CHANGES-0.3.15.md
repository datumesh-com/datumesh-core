# Public API changes, datumesh-core 0.3.14 to 0.3.15

Written from the source diff, not generated: the listings `public-api.txt` and `public-api-all-features.txt` gain the
12 lines below each (default and `--all-features`). **Additions only: nothing was removed or changed.** The types that
gain members are `#[non_exhaustive]` (`ErrorCode`, `Answer`, `Described`, `FindResult`), so each addition is
non-breaking for callers that already exist.

| Item | What |
|---|---|
| `ErrorCode` | Three variants after `WhatifNoSolution`, in 10.2's order: `ListedElsewhere` (`E_LISTED_ELSEWHERE`), `FilesDoc` (`E_FILES_DOC`), `KeyNotHeld` (`E_KEY_NOT_HELD`). `ErrorCode::ALL` is longer (68 entries; the same signature). |
| `Answer::listed_elsewhere(name, mesh)` | Builds `not_covered` with `error` `E_LISTED_ELSEWHERE`, `mesh` and `name` (5.5, spec-0.7.1). `E_ENVELOPE` unless `name` is a function name and `mesh` is the origin of its host (9.6 for an unrooted host). |
| `Answer::mesh()`, `Answer::name()` | Read the `mesh` and `name` members, which are present only with `E_LISTED_ELSEWHERE`. Both are `Option<&str>`. |
| `Described::listed`, `Described::mesh`, `Described::last_seen` | The listed members of a function answer (16.8, spec-0.7.1): `listed` is `bool` (`false` when absent), `mesh` and `last_seen` are `Option<String>`. |
| `FindResult::listed`, `FindResult::mesh`, `FindResult::last_seen` | The same members of a find result (9.6, spec-0.7.1). |

Behaviour changes, not API: `with_error(E_LISTED_ELSEWHERE)` is refused (use `listed_elsewhere`); a class or function
answer ignores members that no describe answer or find result defines (16.8); `E_KEY_NOT_HELD` is refused in every
protocol envelope, and `E_FILES_DOC` is accepted in an `error` envelope.
