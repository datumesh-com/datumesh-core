# ERRATA to result roots draft 4.1.1

12 Dec 2026, under instruction 2026-12-12-11, section 3. These four points came out of U's commitment and audit (REPORT-U-commitment, "Points in 4.1.1 that are unclear"). The version string stays `datumesh-result-roots/4.1.1`. They go into the next draft when there is another reason to cut one. No vector changes with them: E1 widens what a manifest may say and no 4.1.1 vector uses an empty select; E2–E4 are wording.

## E1. An empty select means the whole function (5.5, 5.7)

**The gap.** 5.5 says "A key it does not name is read whole", so a read that names no key reads the whole function. But 5.7's table asks for "a non-empty object" as `select`. A function with no arguments (R's `hist()`) can then never be read in an output, and a read of a whole function must name a key with a range that covers it.

**Proposed wording.**
- 5.7, the `reads` row: "a non-empty list of `{"function", "select"}`: a function name, and an object, **possibly empty,** from argument names to `{"value"}` or `{"lo", "hi"}`."
- 5.5, after "A key it does not name is read whole.": "**A read whose `select` is `{}` reads the whole function;** it is the only read of a function with no arguments."
- 9.7's checks of a read are unchanged: with no selected key there is nothing to check but the function.

## E2. The licence's function name (8.4)

**The gap.** 8.4 computes the licence from "the result's function name", but a result holds many functions.

**What the tools do.**
- `gen_vectors.py` passes the job's last function, `spec[-1]["function"]`.
- The runtime (`u41.rs`) computes the licence only when every input has a first-tier open licence, and refuses any other mix. The name cannot change the licence there, so it does not pass one.
- In `canon.inherit_licence` at 776dffb, the name is used for one thing only: with a restricted input, it picks which declarations in the publisher's key document apply (`declarations.get(fn)`). With open inputs, or none, it is checked as a name and has no other effect.

**Why that function.** The job's `functions` list puts every input before every computed function (5.7), so its last entry is the last computed function, the one the job is run to produce. A declaration that lets a restricted input be used is a declaration for that output. Any other choice would need a rule saying which of the middle functions a declaration covers.

**Proposed wording**, added to 8.4 after its first sentence: "**The result's function name is the `name` of the last entry of the job's `functions` list (5.7),** which is the last computed function, the one the job is run to produce. It matters only for a restricted input: it picks the declarations that apply. With open inputs, or none, the licence does not depend on it."

## E3. A key list whose publisher is the first party (1, 9.6, M4)

**The gap.** 9.6 checks an input dictionary that names its own function against "the publisher's whole stored key set". When the first party published that key list itself (U's two M9 lists, signed by `first.invalid#4e20b3eac7ce7dc4`), the check compares the first party's word with the first party's word. It proves only that the list is stored, not that it is complete.

**Proposed wording.**
- Section 1, "Within the declared key space", replacing its last sentence: "For an input function, the key set is the first party's declared selection of the publisher's cells, and this is all that is claimed for it, except where its dictionary names the function itself **and the function's publisher is not the first party:** then the auditor checks it against the publisher's whole stored key set (9.6, M4). **A key list the first party publishes itself is its declared selection and no more.**"
- 9.6, the M4 paragraph, adding a last sentence: "**When the input's publisher is the first party,** this check confirms only that the list is stored as signed. The key set is then the first party's declared selection, as in every other case, and section 1 claims no more for it."

The planner notes that this narrows the planner's own M4 ruling, and will tell the owner.

## E4. What is committed (1)

**The gap.** The commitment covers every cell the runtime holds. A summand that the calculation folds into a sum without ever storing it has no cell, so it has no leaf and no draw can reach it. In R, the P&L and VaR summands (1,020 states × positions) are never materialised: an auditor can check their sums, but cannot draw one summand. Today a reader learns this only from a report.

**Proposed wording**, a fourth paragraph of section 1, after "Three properties follow" and its list:

"**Only the cells the calculation holds are committed.** A value the calculation forms and folds into a sum without storing it as a cell (a summand inside an aggregate, for example) has no leaf. No draw reaches it, and no receipt can be given for it. The sum is committed and its parts are not. An auditor reaches such a value only by running the job again from the pinned inputs (9.6). A first party that wants a value to be drawable must store it as a function of the job."

The list's heading "Three properties follow" also miscounts its four items; it should read "Four properties follow".
