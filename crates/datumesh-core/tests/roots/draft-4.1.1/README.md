# Draft 4.1.1 of result roots, with its errata

Draft 4.1.1 of result roots, with its errata. Not part of the spec. Copied for the tests of the `roots` feature, by SHA-256.

The files are copied unchanged from the experiments session's handover. Nothing else is copied: not the generator, not the reference verifier. `tests/roots_harness.rs` checks these hashes on every run of the `roots` tests.

| File | SHA-256 |
|---|---|
| SPEC-result-roots.md | 42b4ebeba291f1b4239686e06a65557ffd661b090a901786fc9e4c14af8eb8ce |
| vectors/vectors.json | 239fd9f5e6eda6d946ebabd468f9a0d522fe193fd446f145ff71bbd2c8e9d874 |
| vectors/hand.json | 9b09d757a008df2279d5c73015265e063fc4fd5aa35cd6b9692b31ae77153f96 |
| ERRATA-4.1.1.md | d3372792ffadb02cc5cdc8e31bcd38553a8f75999e0116cd4c3405563d21735c |
| ERRATA-4.1.1-E5-E16.md | 1124f567327398ac2ea07637b8094cc5fa7cb468beddbaffbaa0709d8c398290 |

The errata E1 to E4 count as part of 4.1.1 for this verifier (planner's ruling, 2026-12-12-17 and -18). `ERRATA-4.1.1-E5-E16.md` is the same errata file as later extended with E5 to E16 (13 Dec 2026, the answers to the verifier's twelve questions); its first part is byte for byte `ERRATA-4.1.1.md`, which is kept unchanged. From the planner's ruling 2026-12-13-02 the verifier follows E5 to E16 as well. No vector changed with them; the vectors they call for come with the next draft, and the tests that wait for one are marked `#[ignore = "waits for draft vector <id>"]`. The contract the tests follow is `CONTRACT-roots-verifier.md`, kept beside the repository by the build session.
