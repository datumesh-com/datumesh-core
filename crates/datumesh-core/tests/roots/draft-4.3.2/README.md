# Draft 4.3.2 of result roots

Draft 4.3.2 of result roots (version string `datumesh-result-roots/4.3.2`). Not part of the spec. Copied for the tests of the `roots` feature, by SHA-256, from the experiments session's handover (REPORT-draft4.3.2.md, 14 Dec 2026; planner 2026-12-14-04, 4.3.1 skipped).

The files are copied unchanged. Nothing else is copied: not the generator, not the reference verifier (their SHA-256 were checked: gen_vectors.py 21489c07dee9fba51715149accae80dc57c3b862223402e24149ef86b80a3e80, verify_vectors.py 6ed81bbd6bf8c9dec1ee09b953deae9049136ab98b34475861ad2ab51e687b65). 4.3.2 carries errata E1 to E19 and the owner's ruling on M4: the claim is `all_rows_traced` (final), a first party's claim is reported as `first party` and never tested, `false` is refused at the form check, and with the option on and no claim a dictionary group does not narrow the set.

| File | SHA-256 |
|---|---|
| SPEC-result-roots.md | a134f63f14d3b6a761aec34ffc1e0c8ea66691cdd0c0dc2050abc632831f3297 |
| vectors/vectors.json | b9b1c351d7878d3b9dbb5980cc6f111727ddd03a214f0b86585a08a8e5e070e9 |
| vectors/hand.json | 9b09d757a008df2279d5c73015265e063fc4fd5aa35cd6b9692b31ae77153f96 |

253 vectors, 161 of which must fail; the reference verifier passes 260 checks.
