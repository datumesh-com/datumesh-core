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

---

# E5–E16: the Rust verifier's twelve questions (13 Dec 2026)

Under instruction 2026-12-13-01, answering `from/build/QUESTIONS-roots-4.1.1.md`. Each entry is numbered after the question it answers (Qn). Where the text already decided the point, the entry says so; in every case the wording below is what the next draft carries. **No vector is regenerated now.** The vectors each answer needs are listed at the end, for the next draft.

## E5 (Q1). The stale count at the top

**The gap.** "Files" says `vectors/vectors.json` holds 207 vectors, 128 of which must fail. That is 4.1's count. The file holds 216, 137 must fail (recounted today: 216 vectors, 137 with an expected code). The change list and section 12 already say 216 and 137.

**Wording.** "**The vectors:** `vectors/vectors.json`, 216 vectors, of which 137 must fail." `verify_vectors.py` runs 223 checks (216, six hand-written blocks, one that all six were found), as section 12 says.

## E6 (Q2). Whose declarations count for the licence

**The gap.** E2 names the function the declarations are looked up under (the job's last function), but not whose key document holds them.

**What the tools do.** `canon.inherit_licence` takes "the function's publisher's key document declarations" (its docstring, SPEC 9.2). SPEC 10.3's entitlement check (`check_entitlement`) passes the key document of **the host of the computed function's namespace** (`cell.ns`). `gen_vectors.py` passes a declarations map with no host, and no 4.1.1 vector has a restricted input, so nothing pins this.

**The answer: the host of the last function's namespace,** as SPEC 10.3 does for a computed receipt. The reasons:
- **It is one rule with SPEC.** A declaration is the computed function's publisher saying "I may use this restricted input for this function". A root is a computed result, and its last function is the one the declarations are about (E2), so its publisher is the one who declares.
- **Not the restricted input's publisher.** Its key document can't grant use on someone else's behalf; in SPEC the licensor's terms are outside the mesh, and the declaration is the user's statement.
- **Not simply the first party.** The host of `computed_by` and the host of the last function's namespace are the same in the normal case, when a first party computes under its own host. When they differ, the declaration belongs to the name: a first party computing `bank.example/var` for that bank uses the bank's declaration, not its own. Reading the first party's document there would let any first party declare for another host's function.

**Wording**, added to 8.4 after E2's sentence: "**The declarations are those in the key document of the host of that function's namespace** (SPEC 9.2), as in SPEC 10.3's entitlement check. They are not the first party's, unless it is that host, and never the restricted input's publisher's. A verifier that cannot fetch that document cannot recompute the licence: `E_KEY_UNAVAILABLE`."

## E7 (Q3). The code for an input receipt that fails

**The gap.** 9.1 step 7 says the publisher's receipt "verifies by SPEC 10.1", and the step's code column lists only `E_SIGNATURE`. The reference reports every SPEC 10.1 failure of an input receipt, a malformed receipt or a time-order fault as much as a bad signature, as `E_SIGNATURE`. A missing key document for the input's host comes out as `E_KEY_UNKNOWN`.

**The answer: `E_ROOT_INPUT`, with the receipt's own SPEC code as its cause.** I agree with the planner's lean.
- **Why a root code.** The draft already gathers input faults under `E_ROOT_INPUT` on purpose (section 13, M8): a reader must be able to tell "this root's input is bad" from "this root is badly signed". Reporting an input's bad signature as `E_SIGNATURE` makes it look like the second.
- **Why carry the cause.** The cause is what SPEC 10.1 itself reports for that receipt: `E_SCHEMA`, `E_KEY_UNAVAILABLE`, `E_KEY_DOC`, `E_KEY_UNKNOWN`, `E_KEY_NOT_VALID`, `E_SIGNATURE`, `E_TIME_ORDER` and so on. So a bad signature and a bad time order stay distinct, and a verifier that shares SPEC's receipt code reports SPEC's code unchanged as the cause.
- **Why not SPEC's `E_INPUT_INVALID`.** SPEC uses it for an input of a computed receipt that fails through step 6 (10.1 step 7), which is close. But it belongs to SPEC's recomputation step, and M8 already asks that a root verifier not reuse step 7's codes for the root's own input checks. One family is clearer.

**Wording.**
- 9.1 step 7, first clause: "the publisher's receipt verifies by SPEC 10.1 through step 6 against its publisher's key document; **otherwise `E_ROOT_INPUT`, with the code SPEC 10.1 gives as its cause**".
- 9.1's table, step 7's codes: `E_ROOT_INPUT` (with a cause), `E_ROOT_PATH`, `E_TIME_ORDER`. `E_SIGNATURE` leaves that row.
- Section 13, `E_ROOT_INPUT`: add "an input's receipt that fails SPEC 10.1 through step 6, reported with SPEC's code as its cause".
- **How a cause is written:** a vector's `expect` gains `"cause": "<code>"` beside `"code"`; a verifier reports both. It is the only place a cause is required.

## E8 (Q4). Which bytes are signed, and which bytes are stamped

**The gap.** The draft says "over the id's text" for the signature (8, the `sig` row; 8.2 step 4), "the id's 32 raw bytes" for the token's imprint (8.2 step 5, 8.5), and defines the id as a hash of a JCS text (8.1). Read literally, the signature is over the 64-character hex of the id. The vectors and both scripts sign the JCS text itself, as SPEC 8.3 does for receipts.

**The vectors are right and the words are wrong.** SPEC 8.3: "The signed bytes are exactly the hashed bytes." The draft meant the same and should say it the same way.

**Wording.** 8.1 becomes:

"**Let `payload` be the JCS bytes of the object with `sig` and `time` removed.** Then:
- **the id** is SHA-256(`payload`): 32 bytes, written as 64 lower-case hex wherever an id is written;
- **`sig`** is the Ed25519 signature (SPEC 8.3's: pure Ed25519, no context, no prehash) **of `payload`**, so the signed bytes are exactly the hashed bytes, as in SPEC 8.3;
- **a time token stamps the id's 32 bytes:** its `messageImprint` has `hashAlgorithm` SHA-256 and `hashedMessage` = SHA-256(id), that is SHA-256(SHA-256(`payload`)). It never stamps the hex."

Every other place then says "of `payload`" or "the id's 32 bytes" and points to 8.1: the `sig` row, 8.2 steps 4 and 5, and 8.5. The phrase "the id's text" goes everywhere. 8.5's planned vector "an imprint over the id's hex text" stays: it is the wrong form a verifier must refuse.

## E9 (Q5). A limit on the length of sums

**The gap.** `sum`, `abs_sum` (5.7) and `num(x)` (6.2) have "no length limit". A verifier with a fixed width (the Rust tests use a 300-digit floor) can then neither accept every valid root nor refuse a long one by the text. 3.1 refuses a sum whose exponent passes `i16`, with `E_ROOT_SUM`, but says nothing of the digits.

**What a real sum can reach.** A cell's number has at most 128 characters, so its magnitude is below 10¹²⁸ and it has at most 126 digits after the point. A sum of fewer than 10¹⁹ cells is therefore below 10¹⁴⁷ with at most 126 decimals: at most 275 characters as canonical text, sign and point included.

**The rule: 300 characters.** Every sum value is canonical text (3.1, so no `-0`, E16) of at most 300 characters. That holds 25 characters above anything a function under 10¹⁹ cells can produce, matches the tests' 300-digit floor (300 characters never hold more than 300 digits), and keeps the exponent within ±300, so `i16` follows and 3.1's exponent rule becomes a consequence, kept as a statement.

**Codes, by where the value is.**
- **A stated value that breaks the form,** too long included, takes its structure's form code, the same as any other malformed member there: `sum` or `abs_sum` in an entry is `E_ROOT_MANIFEST`; `S` or `A` in a path node or a top leaf's fields is `E_ROOT_PATH`. These are checked before any arithmetic.
- **A sum the verifier computes** (a combine in 6.2, or the parts' total in 9.3 step 0) that would pass 300 characters is `E_ROOT_SUM`. A first party that commits such a function has made a root no verifier must accept.

**Wording.**
- 5.7's table and 6.2: replace "with no length limit" by "**at most 300 characters** (E9)".
- 3.1, the last bullet: "A sum is at most 300 characters as canonical text (E9), so its exponent fits `i16le`. A computed sum that would pass this is `E_ROOT_SUM`; a stated one is a form fault of its structure."

## E10 (Q6). The interim time rule covers every `valid_to`

**The gap.** 8.2 step 5's interim rule refuses every object whose key has `valid_to`. A key ending in 2099 is refused too. The test writer asked whether that was meant.

**It is meant,** and stays: it fails closed until the token vectors exist (the owner-side ruling of 4.1). A key with `valid_to` is exactly a key whose roots need a token, and no verifier can yet show it checks a token alike. A far-off `valid_to` changes nothing: the theft the rule guards against is backdating `issued` before a revocation, and a revocation can come at any time before `valid_to`.

**Wording**, added to the interim rule: "**This includes a key whose `valid_to` is far in the future.** It is not a slip: any `valid_to` means the key may be revoked before it, and until token vectors exist no verifier can show it checks the token alike. A first party that wants its roots verified now signs with a key that has no `valid_to`."

## E11 (Q7). A missing key document

**The gap.** 8.2 step 2 gives `E_KEY_UNKNOWN` when the key cannot be found "in the host's key document", and so does the reference when there is no document at all. SPEC separates the two: no document (not fetched, not supplied, or a host with no keys) is `E_KEY_UNAVAILABLE` (SPEC 9.3); a document without that key id is `E_KEY_UNKNOWN`.

**SPEC's codes are right; the draft follows them.**

**Wording**, 8.2 step 2: "**The key.** It obtains the key document of the host `computed_by` names by SPEC 9.3, else `E_KEY_UNAVAILABLE` (or `E_KEY_DOC` when the document is malformed), and finds the key in it, else `E_KEY_UNKNOWN`." Step 0's codes in 9.1's table gain `E_KEY_UNAVAILABLE` and `E_KEY_DOC`. For an input's publisher the same codes arise inside SPEC 10.1 and are reported as causes under `E_ROOT_INPUT` (E7).

## E12 (Q8). Draws when every cell is zero

**The gap.** When a sum function's `abs_sum` is 0, 9.3's `x` is always 0, `x < A_left` never holds, and the walk ends at the last cell every time: a draw that names one fixed cell. 9.4 has the same gap when the size column's `A` is 0.

**The answer: no value draw; the auditor draws by cell instead and says so.**
- **The value draw has nothing to weight by,** and its bound (9.5: `D < p(n, α) · A_f`) is about overstatement of committed magnitude, which is zero. It proves nothing here.
- **But "all zero" is itself a claim to check.** Step 0 confirms the parts' `A` total 0, which still rests on the first party's word about each part. A draw by cell reaches cells at random and verifies each by 9.1, so a nonzero cell committed under a zero `A` is caught (its path fails). That is the useful test, so it replaces the value draw rather than refusing the audit.
- **It is not a fault of the first party,** so there is no error code. A function whose values are all zero is valid.

**Wording**, a new paragraph at the end of 9.3: "**When `A_f` is 0, after step 0, there is no value draw.** The auditor draws by cell (9.2) instead, with the same `n`, under 9.2's labels, and its report says that it did. The bound for that function is 9.5's by cell. The same holds for 9.4 when the size column's `A` is 0." 9.4 step 1 gains "(when `A_size` is 0, see 9.3)".

## E13 (Q9). The draw by value: the walk and the running total

**The gap.** 9.3 states the draw as a walk: a part by its share of `A_f`, then down the part's tree. The reference computes it as a running total of `|v|` over the cells in index order. The text does not say these are the same draw, or how a boundary is decided.

**Both are right, and they are the same draw.** Parts hold consecutive indices (part `j` holds `jP … jP + P − 1`, 5.3), a part's tree keeps its leaves in index order (6.1), and every node's `A` is the sum of `|v|` below it (6.2). So "go left if `x < A_left`, else subtract and go right" lands on the first cell, in index order, at which the running total of `|v|` passes `x`. Cells with `v = 0` are never drawn, and an `x` exactly on a boundary goes to the later cell, in both.

**The fix is to define the result, and keep the walk as the way to reach it.** An auditor holding only paths needs the walk; one holding every cell may take the total; neither may differ at a boundary.

**Wording**, replacing 9.3's three-line block's intent:

"**The drawn cell** for `t` is the first cell `c`, in index order, with `x < Σ_{i ≤ c} |v_i|`, where `x = u(f ‖ "#value#" ‖ decimal t) / 2^256 × A_f`, exactly, as a rational. A cell with `v = 0` is never drawn. **An auditor finds it by the walk:** the first part whose running total of `A` passes `x`, then, with `x` reduced by the `A` of the parts before it, down the part's tree, left when `x < A_left`, else `x = x − A_left` and right. The two give the same cell (5.3, 6.1, 6.2), and an auditor that holds every cell may use the running total instead."

## E14 (Q10). The `tries` of a draw by cell

**The gap.** 9.2's draw stops at `n` distinct indices or after `50n` tries, and `audit/draw-by-cell` records `"tries": 7`. The reference does not check it, and the text does not define the number.

**My view: define it and check it.** `tries` is part of the draw's result. It tells a reader of an audit report where the draw stopped, and it is the only thing that separates a draw that ended at `n` from one that hit the cap with fewer indices (then the bound of 9.5 holds for the number actually drawn). An implementation that counts a skipped duplicate wrongly, or starts `t` at 1, gives the same indices in most cases but a different `tries`; checking it catches that.

**And close the cap's only real case.** The cap matters in practice only when `n` is near or above `size_f`. So: `n` is at most `size_f`, and an auditor who wants `n ≥ size_f` checks every cell and draws nothing.

**Wording**, 9.2: "**`tries`** is the number of labels used, `t = 0 … tries − 1`; the draw stops at the first `t` that brings it to `n` distinct indices, or at `tries = 50n`. An audit report states the indices and `tries`, and a checker of the report recomputes both. `n ≤ size_f`; for `n ≥ size_f` the auditor checks every cell, which is not a draw." The reference compares `tries` in the next draft.

## E15 (Q11). A non-empty select on a function with no arguments

**The gap.** E1 says an empty `select` reads the whole function and is the only read of a function with no arguments. It does not say what a non-empty one is. The Rust tests require `E_ROOT_MANIFEST`.

**The text already decides it,** by 9.7: a read "selects only its keys", and a select naming a key the function does not have is `E_ROOT_MANIFEST`. A function with no arguments has no keys, so any named key is such a key. The tests are right.

**Wording**, added to E1's 5.5 sentence: "**A non-empty `select` on a function with no arguments names a key the function does not have,** and is `E_ROOT_MANIFEST` (9.7)."

## E16 (Q12). `-0` in sum triples

**The gap.** 5.7 refuses `-0` as an entry's `sum` or `abs_sum` (and the reference checks it there). The `S` and `A` of a path node or a top leaf's fields are checked only against the reference's number pattern, which admits `-0`. SPEC 3.1 refuses `-0`.

**Refuse it everywhere.** It matters beyond form: `num(-0)` and `num(0)` are the same bytes (`c = 0` either way, 3.1), so a node carrying `-0` hashes the same as one carrying `0`. Two texts for one hash is the kind of malleability the canonical form exists to stop.

**Wording**, in 6.2 after `num(x)`: "**`S` and `A`, wherever a verifier receives them** (a path's nodes, a part's top-leaf fields, an entry's `sum` and `abs_sum`), **are canonical numbers by 3.1: no `-0`, at most 300 characters (E9).** A violation is a form fault of the structure that carries it: `E_ROOT_PATH` in a path or top leaf's fields, `E_ROOT_MANIFEST` in an entry." The reference's pattern for `S` and `A` gains the `-0` refusal in the next draft.

## Vectors for the next draft

None is generated now. Expected codes as above.

| vector | for | expect |
|---|---|---|
| top-of-file count | E5 | text only |
| `object/licence-declared-by-namespace-host`: a restricted input, the declaration in the last function's namespace host's document | E6 | verified, the restricted licence |
| `object/bad-licence-declared-by-first-party-only`: the same, with the declaration only in the first party's document of another host | E6 | `E_ROOT_LICENCE` |
| `result/bad-input-receipt-tampered` (changed) | E7 | `E_ROOT_INPUT`, cause `E_SIGNATURE` |
| `result/bad-input-key-document-missing` | E7, E11 | `E_ROOT_INPUT`, cause `E_KEY_UNAVAILABLE` |
| `result/bad-input-receipt-time-order`: an input receipt with `asof` after its own `issued` | E7 | `E_ROOT_INPUT`, cause `E_TIME_ORDER` |
| `object/bad-signed-id-hex`: `sig` made over the id's hex, not `payload` | E8 | `E_SIGNATURE` |
| the four token vectors already promised in 8.5, with the imprint as E8 states it | E8, E10 | as 8.5 |
| `object/bad-sum-too-long`: an entry's `sum` of 301 characters | E9 | `E_ROOT_MANIFEST` |
| `result/bad-path-S-too-long`: a path node's `S` of 301 characters | E9 | `E_ROOT_PATH` |
| `tree/sum/300-characters`: a sum of exactly 300 characters | E9 | verified |
| `tree/sum/bad-combine-past-300`: two children within 300 whose sum is 301 | E9 | `E_ROOT_SUM` |
| `object/bad-revoked-far-future`: a key with `valid_to` in 2099 | E10 | `E_ROOT_TIME` |
| `object/bad-key-document-missing`: no document for the host of `computed_by` | E11 | `E_KEY_UNAVAILABLE` |
| `audit/draw-by-value-all-zero`: a sum function of zeros | E12 | step 0 passes; the draw is 9.2's, with its indices and `tries` |
| `audit/draw-by-value-zeros-between`: some cells zero, so that boundaries and zero cells are exercised | E13 | indices; no zero cell drawn |
| `audit/draw-by-cell` (changed: `tries` checked) | E14 | as now, `tries` 7 |
| `audit/draw-by-cell-n-equals-size` | E14 | refused as a draw (`n ≥ size_f`: check every cell) |
| `manifest/bad-select-on-no-arguments` | E15 | `E_ROOT_MANIFEST` |
| `result/bad-path-minus-zero`, `audit/bad-sums-minus-zero` | E16 | `E_ROOT_PATH` |

**The reference verifier's changes, for the next draft:** E7 (input faults and their cause), E11 (`E_KEY_UNAVAILABLE`), E9 and E16 (the form of `S` and `A`), E12 (no value draw at `A_f = 0`), E14 (check `tries`). E13 needs none.

**On the note to the planner** (`roots::sign_object`): nothing in the text needs it. The errata's re-signing is over `payload` as E8 states, so a core function that signs arbitrary bytes is the test writer's convenience, the planner's call.
