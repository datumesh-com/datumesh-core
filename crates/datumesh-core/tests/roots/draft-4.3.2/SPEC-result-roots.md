# Result roots: a commitment to every cell of a calculation

**Draft 4.3.2, for the build session.** Version string `datumesh-result-roots/4.3.2`, the `result` kind only. Drafts 1–4, 4.1, 4.1.1, 4.2, 4.3 and 4.3.1 are kept in `draft1/` to `draft4/`, `draft4.1/`, `draft4.1.1/`, `draft4.2/`, `draft4.3/` and `draft4.3.1/`.

This draft answers the build session's review of draft 4 (`REVIEW-result-roots-draft4.md`: findings N1–N15 and 62 probes) and the owner's rulings on it. Where a ruling differs from the review's fix, the ruling is followed. Section 14.1 lists every finding and every probe that draft 4 handled wrongly, with how it is closed and its vectors. Section 14.2 keeps draft 4's table for the draft 3 review. **4.1.1** answers the second review (`REVIEW-result-roots-draft4.1.md`: findings M1–M9 and 37 probes) and the planner's rulings on it (instruction 2026-12-12-06); section 14.0 lists them. **4.2** folds in the nineteen accepted errata of 4.1.1 (`ERRATA-4.1.1.md`: E1–E4 from U's commitment, E5–E16 answering the Rust verifier's twelve questions, E17–E19 on three of its choices); section 14.00 lists them. **4.3** changes only what review point M4 needs, by the owner's ruling of 13 Dec 2026; section 14.000 says where. **4.3.1** gives the claim its final name, `all_rows_traced` (the owner's choice of 13 Dec 2026), and states three rulings of the planner on the full key set option (instruction 2026-12-13-19); section 14.0000 says where. **4.3.2** withdraws the third of those rulings (instruction 2026-12-14-01): with the option on and no claim, a dictionary group does not narrow which stored keys an input must commit, as in 4.3; section 14.0000 says where.

**4.3 changes no byte of sections 3, 4, 6 and 11.** It adds one optional member to an input function's entry (`whole_key_set` in 4.3, `all_rows_traced` since 4.3.1), which is in the entry hash when present, and it changes the version string. So every `sig`, every object id, and every draw that an object id seeds differ from 4.2's. No job, manifest, leaf or root of a 4.2 vector changes.

**4.3.2 changes no byte of sections 3, 4, 6 and 11 either,** nor any object's form: only the version string, and so every `sig`, object id and draw seeded by an object id.

**4.3.1 changes no byte of sections 3, 4, 6 and 11 either.** It renames the member, so an entry that carries it hashes differently, and it changes the version string. So every `sig`, object id and draw seeded by an object id differs from 4.3's. No job, manifest, leaf or root of a vector without the member changes.

**Sections 3, 4 and 6 are unchanged in their bytes since 4.1.1.** 4.2 changes which values are accepted (the JSON kind first, E18; a sum at most 300 characters and never `-0`, E9, E16; every count below 2⁶⁴, E19), not how any accepted value is encoded. Section 11's six hand-written preimages hold no version string, so they and `vectors/hand.json` are byte-identical to draft 4's. Only the root object carries the version, so every signed root object, and so every `sig`, differs from 4.1.1's; no job, manifest, leaf or root does.

**Files:**
- **The vectors:** `vectors/vectors.json`, 253 vectors, of which 161 must fail. Every must-fail vector carries its expected code, and one refused for an input's receipt also its cause (E7). A vector made for a probe of the review names it (`"probe": "D10"`).
- **`gen_vectors.py`** generates the vectors from this text. It imports only the standard library and `tools/canon.py` of the spec repository at commit `776dffbff9b36c136292e26b3f0dbdbb467c1424` (copied to `spec776/`).
- **`verify_vectors.py`** checks the vectors. It imports nothing from the generator, only the standard library, `canon.py` and PyNaCl. It has its own encoders, trees, index rule, object, manifest and audit checks, written from this text. It also reads the hand-written bytes of section 11 from this file and compares their SHA-256 with its own results.

**Revisions cited:**
- **SPEC is spec-0.7.3**, the revision the build targets: commit `b3d2a22` of the spec repository, as vendored by the build session's verifier `datumesh 0.7.3`. Section numbers are its own.
- **The tools are from `776dffb`.** Its `canon.py` checks the six older types, argument names (`check_arg_name`) and function names. `integer`, `year` and `month` are checked by spec-0.7.3's 3.9 rules, which the two scripts write out. Their codes, `E_CANON_INTEGER`, `E_CANON_YEAR` and `E_CANON_MONTH`, are spec-0.7.3's own (its `ERROR_CODES`).

Key words: **must**, **must not**, **should** and **may** are used as in RFC 2119.

**What changed since 4.3.1 (4.3.2):**
- **A dictionary group does not narrow the set, with the option on and no claim** (9.6). An input without the claim must commit every key the publisher stores inside its regular groups' ranges, whatever its dictionaries hold. So a dictionary that leaves out a value the publisher stores is refused with `E_ROOT_DICT`, as in 4.3. 4.3.1's reading, that a dictionary group was unrestricted, is withdrawn: with it, `--check-all-rows` would not catch an input that names its rows in a dictionary and leaves some out.
- `audit/key-set-dictionary-option-on` (passed in 4.3.1) is refused again, as `audit/bad-key-set-dictionary-incomplete`. New vector `audit/key-set-dictionary-complete` passes: a dictionary that holds every value the publisher stores. 253 vectors in all, 161 must fail.
- Everything else of 4.3.1 stands: the name `all_rows_traced`, a first party's claim never tested, `false` refused at the form check, and `audit/bad-key-set-not-stored`.

**What changed since 4.3 (4.3.1):**
- **The claim is named `all_rows_traced`**, final (it was `whole_key_set`, provisional, in 4.3). In words for a reader: every row the publisher had as of `asof` is traced (5.4).
- **A claim on a first party input is never tested.** With the option on it is reported as `first party`, whether it is true or false, since the first party can make its own key set anything it likes (9.6).
- **`false` is refused at the form check whatever the option** (5.4), as in 4.3; now said in words.
- **Without the claim, a dictionary group is unrestricted, with the option on** (withdrawn in 4.3.2). Only regular groups select by range. 4.3's vectors read "the keys of K that lie in its regular groups' ranges" as requiring a dictionary to hold every stored value inside the ranges; the ruling is the other way (9.6). So `audit/bad-key-set-option-on` now passes, renamed `audit/key-set-dictionary-option-on`.
- 2 new vectors (252 in all, 160 must fail): `audit/bad-key-set-not-stored` and `audit/key-set-claim-first-party-false`.

**What changed since 4.2 (4.3), by the owner's ruling on M4:**
- **An input's key set is the first party's declared selection** (1, 9.6). "Within the declared key space" is all that is claimed. A dictionary of an input that names that input itself is legal and carries no check of completeness.
- **The count is fixed, and deeper levels are not counted.** The number of cells committed for each input function is its entry's `size`, fixed by the signed object, as in 4.2. What an input was computed from is fixed by that input's own receipt, and a result does not walk or count it (9.6).
- **The full key set option** belongs to the audit, not to the object. With it on, the auditor checks every input against the publisher's whole stored key set obtained from the mesh, as 4.2 checked a self-named input dictionary (9.6).
- **An optional claim, `all_rows_traced`** (`whole_key_set` in 4.3): the first party may state, in an input's entry, that it committed the publisher's whole stored key set as of `asof`. With the option off it is accepted as a claim and not tested. With it on, it must hold. Where the publisher is the first party it proves nothing (5.4, 5.7, 9.6).
- 11 new vectors (250 in all, 160 must fail); no 4.2 vector rested on the full key set check, so none is split. Every other vector is 4.2's, apart from the version string and what it changes.

**What changed since 4.1.1 (4.2):** the errata E1–E19, each as `ERRATA-4.1.1.md` proposed it (14.00).
- **Wording only (E1–E5, E13, E17):** an empty `select` reads the whole function (5.5, 5.7); the licence's function name is the job's last (8.4); a key list the first party publishes itself is its declared selection (1, 9.6); only cells the calculation holds are committed, and "Four properties follow" (1); the stale count at the top; the draw by value defined by its result, the walk kept as the way to reach it (9.3); a size column names an input (vector only).
- **Codes:** an input's receipt that fails SPEC 10.1 is `E_ROOT_INPUT` with SPEC's code as its `cause` (E7, 9.1 step 7, 13); a missing key document is `E_KEY_UNAVAILABLE`, a malformed one `E_KEY_DOC` (E11, 8.2 step 2); a value of the wrong JSON kind is `E_CANON_TYPE` everywhere section 3 applies, ranges' `lo`, `hi` and `step` included (E18, 3).
- **Limits:** a sum is at most 300 characters (E9, 3.1, 5.7, 6.2); `S` and `A` are never `-0` wherever received (E16, 6.2); every count is below 2⁶⁴, and so is a range's width and the product of widths (E19, 5.1, 5.3, 5.7).
- **The licence's declarations** are those of the host of the last function's namespace (E6, 8.4).
- **Signed bytes:** `sig` is over `payload`, the bytes the id hashes, and a token stamps the id's 32 bytes (E8, 8.1).
- **Audits:** at `A_f = 0` the value draw becomes a draw by cell (E12, 9.3); `tries` is defined and checked, and `n ≥ size_f` is not a draw (E14, 9.2). The interim time rule covers every `valid_to`, however far off (E10, 8.2); the four time-token vectors are **not** in 4.2 and come in a later draft.
- 23 new vectors and 3 changed (239 in all, 155 must fail); `verify_vectors.py` makes the reference changes the errata list.

**What changed since 4.1 (4.1.1):**
- **An input's receipt is of the entry's function and version (M1, blocking).** 9.1 step 7 compares its `ns/fn` and `fn_hash` with the entry's, else `E_ROOT_INPUT`.
- **An input's receipt is not a withdrawal (M2),** else `E_ROOT_PATH`; and it was issued at or before the result (M5), else `E_TIME_ORDER` (9.1 step 7). A note on key rotation is added (9.6).
- **Outputs' reads are checked against the job and the entries (M3)** by a reader of the whole manifest (9.7).
- **An input's key set (M4, the planner's ruling, open to the owner; replaced in 4.3).** A dictionary of an input function that names that same function in `from` is checked by the 9.6 auditor against the publisher's whole stored key set, obtained from the mesh. In every other case an input's key set is the first party's declared selection, and section 1 says that this is all that is claimed.
- **Smaller points:** step 1 checks `inputs_root` when there are no inputs (M6); 5.7 requires `abs_sum ≥ |sum|` (M7); section 13 names SPEC's relation under `E_ROOT_INPUT` (M8); 5.2 states what a required `from` costs (M9).
- 9 new vectors (216 in all, 137 must fail).

**What changed from draft 4 to 4.1:**
- **No input functions (N1).** `inputs_root` is then SHA-256 of the empty string (6.3).
- **The sums are checked (N2).** Before any value or size draw, the auditor checks every part's `S` and `A` against the entry's `sum` and `abs_sum`, else `E_ROOT_SUM` (9.3 step 0).
- **Exact forms (N3).** The function entry, the group, the dictionary descriptor, the output entry and the job have exact members and forms (5.7). A step passes the number check and is whole for integer, date, year and month. A regular group has one key. Argument names pass `check_arg_name`. `0 ≤ part_bits ≤ 32`, and a function has fewer than 2³² parts.
- **The job is tied to the object and the entries (N4),** and `E_ROOT_JOB` is per host and covers `manifest_root` (N5) (8.3, 9.1).
- **Inputs (N6).** An input's receipt is at or before the result's `asof`, else the new code `E_ROOT_INPUT` (9.1 step 7). The 9.6 auditor checks that every stored function the calculation reads is an input.
- **The time token (N7), in text only.** Its exact form and its acceptance rule are stated (8.2, 8.5). Until token vectors exist, a verifier refuses every object whose key has `valid_to`, with `E_ROOT_TIME`.
- **The root object's other forms (N8):** `beacon`, `sig` in lower-case hex, `asof ≤ issued`, and `cells` checked by a reader of the whole manifest (8, 9.7).
- **The draw by size (N9)** has a checked step 0, and its index is computed by 5.3 from `size_keys` (9.4).
- **The dictionary stays inside the entry (owner's ruling), and names its source (N10):** `from` gives the input function whose key set it is (5.2).
- **The largest dictionary is 65,536 entries and 1 MiB of JCS (owner's ruling, N15),** replacing D = 4,096 (5.6).
- **Receipt hashes are kept in a column beside the input columns (owner's ruling).** They are written once and not re-read (9.6, 10).
- **Outputs name their cells by a JSON selector,** not by an address text (5.5, N14).
- **A vector for every probe** that draft 4 accepted, crashed on or refused with the wrong code (12, 14.1). The receipt's `part` is checked (N12), and the order of 5.2's checks is the verifier's (N13).

## 1. Purpose

A first party runs a calculation, which may have millions of cells. It wants to give anyone one short signed object that fixes the value of every cell and every input it used. Later it hands out any cell with a proof that it is the committed one, and a third party checks it.

Four properties follow:
- **One value per cell.** After signing, the first party can't change a cell, including one it was never asked about. Nor can it prove two values for one cell. Every cell has exactly one computed place (5), so this holds by structure.
- **Within the declared key space.** The commitment covers the key space the manifest declares: the product of each function's groups (5). A key outside it has no place, and no draw reaches it. The first party chooses the groups, so it could leave a key out. For a dictionary built from another function, that is checked by the 9.6 auditor against the input the dictionary names as its source (`from`, 5.2) (N10). **For an input function, the key set is the first party's declared selection of the publisher's cells, and "within the declared key space" is all that is claimed for it (M4, 4.3).** A dictionary of an input that names that input itself is legal and carries no check of completeness. The number of the input's cells is fixed by the signed object (5.3, 5.4), but a root made this way says nothing about whether the publisher stores keys that were left out. Two optional things go further (9.6): the first party may claim, in the input's entry, that it committed the publisher's whole stored key set (`all_rows_traced`, 5.4); and an auditor may turn on the full key set option, which tests that claim (unless the first party is the publisher), or else that the input commits every stored key inside its regular groups' ranges and no other, against the publisher's stored keys obtained from the mesh. **A key list the first party publishes itself is its declared selection and no more** (E3), and a claim on it proves nothing.
- **Audits by draw.** An auditor draws cells with its own nonce, chosen after it holds the object. A first party that falsified a share of its cells, or a share of a summed total, is then caught with a probability the auditor can state (9.5).
- **Fixed inputs.** Input leaves bind the publishers' signed receipts. An auditor who holds the pinned inputs rebuilds the inputs' root and compares it (9.6).

**Only the cells the calculation holds are committed (E4).** A value the calculation forms and folds into a sum without storing it as a cell (a summand inside an aggregate, for example) has no leaf. No draw reaches it, and no receipt can be given for it. The sum is committed and its parts are not. An auditor reaches such a value only by running the job again from the pinned inputs (9.6). A first party that wants a value to be drawable must store it as a function of the job.

The structure, from the bottom up:
1. one leaf per cell (4);
2. each function is dense, with the index computed from the key (5), and is cut into parts of 2^`part_bits` leaves, each part a plain tree or a sum tree (6);
3. one top tree over all parts, in the job's order (6.3);
4. a manifest tree over the functions' entries (5.4);
5. one signed root object (8).

## 2. Terms

| term | meaning |
|---|---|
| **Cell** | One value of one function at one set of arguments (`fn(arg: value, …)`). |
| **Typed value** | A value of one of spec-0.7.3's nine types, in its lexical form (SPEC 3): `number`, `string`, `boolean`, `date`, `instant`, `blob`, `integer`, `year`, `month`. |
| **Key** | A cell's arguments. |
| **Group** | One or more key positions of a function, indexed together: a regular range (one position) or a dictionary (one or more positions) (5.1, 5.2). |
| **Role** | `input` (stored cells the calculation read), `computed` (cells it computed) or `output` (a read of the result, which has no leaves) (5.5). |
| **Kind** | All the cells of one function. A function has exactly one entry, so a kind and a function's entry are the same. |
| **Part** | A run of 2^`part_bits` consecutive indices of one function, the last one possibly shorter. Each part has its own tree. |
| **Manifest** | The list of the result's entries, one per function and one per output, in the job's order (5.4). |
| **Job** | What was asked: the functions, the inputs' root, `asof` and the arithmetic (8.3). |
| **Root** | The top tree's hash over all parts (6.3). |
| **Root object** | The signed JSON object that names the root, the manifest root, the inputs' root and the job (8). |

**Notation.**
- `SHA-256` is FIPS 180-4.
- `u8`, `u16le`, `u32le` and `u64le` are unsigned little-endian integers of 1, 2, 4 and 8 bytes. `i8`, `i16le`, `i32le` and `i64le` are the signed ones, in two's complement.
- `‖` is concatenation.
- `JCS` is RFC 8785, as `canon.jcs` implements it.
- `MTH` is 6.1's tree hash.

## 3. Values

**Before encoding, a value is checked by its type's lexical rules, and anything else is refused.** This applies to every value and argument, in a receipt and in the manifest (a range's `lo` and `hi`, a dictionary's entries). The rules are SPEC 3's, with SPEC's codes:
- **First the JSON kind (E18).** A value of type `boolean` is a JSON boolean, and a value of any other type is a JSON string, else `E_CANON_TYPE`, wherever this section applies: a cell's value and arguments, a range's `lo`, `hi` and `step`, a dictionary's entries, and a read's `value`, `lo` and `hi`. The lexical rules below then apply to the string. The `integer`, `year` and `month` bullets keep their codes for a string spelled wrongly. Vectors `value/bad-integer-json-number`, `result/bad-range-lo-json-number`, `result/bad-step-json-number`.
- **number** (SPEC 3.1, 4.5): canonical text, no exponent, no `+`, no leading or trailing zero, no `-0`. Otherwise `E_CANON_NUMBER`. More than 128 characters is `E_CANON_LIMIT`, measured on the text as given.
- **string** (3.5): NFC, no U+0000 and the other forbidden code points, else `E_CANON_STRING`. More than 1,024 bytes is `E_CANON_LIMIT`.
- **date** (3.2): `YYYY-MM-DD`, years 0001–9999, a real day. Otherwise `E_CANON_DATE`; `20240315`, `2024-02-30` and `0000-01-01` are all refused.
- **instant** (3.3): `YYYY-MM-DDTHH:MM:SS.ffffffZ`. `23:59:60` and `24:00:00` are refused with `E_CANON_INSTANT`.
- **boolean**: the JSON values `true` and `false` only. The string `"true"` and the number `1` are refused with `E_CANON_TYPE`.
- **blob** (3.7): lower-case hex, a length with no leading zero, a lower-case media type. Otherwise `E_CANON_BLOB`.
- **integer** (3.9): `-?(0|[1-9][0-9]*)` in ASCII, not `-0`, else `E_CANON_INTEGER`. More than 128 characters, sign included, is `E_CANON_LIMIT`.
- **year** (3.9): exactly four ASCII digits, `0001`–`9999`, else `E_CANON_YEAR`. `0000` is refused.
- **month** (3.9): `YYYY-MM`, a year as above and a month `01`–`12`, in ASCII, else `E_CANON_MONTH`.

The first six are checked by `canon.check_scalar`. The scripts implement the last three as spec-0.7.3 states them. Full-width digits (`２０２６`) fail every pattern, because the patterns are ASCII.

Vectors: `value/bad-00` to `value/bad-40` (one per spelling in finding 2, and the limits) and `leaf/bad-argument-spelling`.

**After the check, a typed value has exactly one encoding:** one tag byte and its payload.

| type | tag | payload |
|---|---|---|
| number with an i64 value | `0x08` | `i64le`: a number whose value is an integer in [−2⁶³, 2⁶³) |
| number, form 1 | `0x01` | any other number with −2¹²⁷ < c < 2¹²⁷ and −128 ≤ e ≤ 127: `c` as 16 bytes, then `e` as `i8`. **−2¹²⁷ is excluded, so it goes to form 2 with n = 16.** |
| number, form 2 | `0x02` | any other number: `u8 n`, `c` as `n` bytes (n minimal), then `e` as `i16le` |
| string | `0x03` | `u16le` length in bytes, then the UTF-8 |
| date | `0x04` | `i32le`: days since 1970-01-01, proleptic Gregorian |
| instant | `0x05` | `i64le`: microseconds since 1970-01-01T00:00:00.000000Z |
| boolean | `0x06` | `u8`: `0x00` false, `0x01` true |
| blob | `0x07` | the 32-byte SHA-256, `u64le` length, `u16le` media-type length, the media type |
| integer | `0x09` | `i64le`: an `integer` in [−2⁶³, 2⁶³) |
| integer, wide | `0x0a` | `u8 n`, then the integer as `n` bytes in two's complement, `n` minimal |
| year | `0x0b` | `u16le`: 1–9999 |
| month | `0x0c` | `u16le` year, then `u8` month 1–12 |

- **`integer` and `number` are different types.** The integer 5 is `0x09…` and the number 5 is `0x08…` (vector `value/integer-vs-number`). A leaf binds which type its cell holds.
- **The length fields hold every value SPEC allows:**
  - a string, at most 1,024 bytes, in a `u16le`;
  - a media type, at most 128 characters, in a `u16le`;
  - a function name, at most 512 characters, in a `u16le`;
  - an argument name, at most 64 characters, in a `u8`;
  - the argument count, in a `u8`.
- **No step parses these bytes back.** A verifier always encodes from JSON, so this document defines no decoding fault (finding 6).

### 3.1 Numbers

A canonical number `v` is read as `v = c × 10^e`, where `c` has no trailing zero digit. Zero is `c = 0`, `e = 0`.

```
0x08, when e >= 0 and -(2^63) <= c * 10^e < 2^63:     0x08 ‖ (c * 10^e) as i64le
form 1, otherwise, when -(2^127) < c < 2^127
        and -128 <= e <= 127:                         0x01 ‖ c as 16 bytes ‖ e as i8
form 2, otherwise:                                    0x02 ‖ u8 n ‖ c as n bytes ‖ e as i16le
```

- **`n` is minimal:** the least `n` with `−2^(8n−1) ≤ c < 2^(8n−1)`.
- **A cell's number has at most 128 characters,** so its exponent fits `i8`, and a cell is in form 2 only when |c| ≥ 2¹²⁷.
- **Exponents past `i8` appear only in sums** (6.2). Vector `tree/sum/exp-past-i8` gives a sum S = 10¹²⁸.
- **A sum is at most 300 characters as canonical text (E9), so its exponent fits `i16le`.** A computed sum that would pass this is `E_ROOT_SUM`; a stated one is a form fault of its structure (5.7, 6.2). A function of fewer than 10¹⁹ cells can't pass 275 characters. Vectors `tree/sum/300-characters` (accepted) and `tree/sum/bad-combine-past-300`.

### 3.2 Bytes this document assigns

**One grammar, one first byte.** Every SHA-256 preimage in this document starts with a byte that names its grammar, and no two grammars share a byte.

| byte | preimage | section |
|---|---|---|
| `0x00` | a result cell's leaf: name, arguments, value | 4 |
| `0x01` | a plain node: two child hashes (RFC 9162's node prefix) | 6.1 |
| `0x02` | a sum node: two `(h, S, A)` triples | 6.2 |
| `0x03` | an input leaf: the publisher's receipt hash | 4 |
| `0x04` | a dictionary entry: code and key | 5.2 |
| `0x05` | a top leaf: entry hash, part number, part root (and its S and A) | 6.3 |
| `0x06` | a manifest entry: its JCS text | 5.4 |
| `0x07`–`0xff` | reserved. A later grammar, such as a batch-root or write-log leaf (8.6), takes a new byte from here. | |

**Value tags:** `0x00` is never a tag. `0x01`–`0x0c` are assigned as in the table of section 3. `0x0d`–`0xff` are reserved for types of later releases.

The root object (8) and the job (8.3) are not tree preimages. Their hashes are SHA-256 of their JCS text, as SPEC hashes its own objects.

## 4. Leaves

**A computed cell's leaf binds its name, arguments and value:**

```
leaf = SHA-256( 0x00 ‖ u16le len(F) ‖ F ‖ u8 k ‖ arg_1 ‖ … ‖ arg_k ‖ value(v) )
arg  = u8 len(name) ‖ name ‖ value(a)
```

- `F` is the function's full name (`namespace/name`), checked by `canon.check_function_name`.
- The `k` arguments come in ascending order of their names' UTF-8 bytes.
- Each argument and the value are typed values (3), checked first.
- **The leaf binds the function's name, not its `fn_hash`.** Within one result, a name has one entry and so one `fn_hash` (5.4). Leaves of one name under two bindings are told apart only by the manifest entry their part belongs to (6.3).

**An input cell's leaf binds the publisher's signed receipt (ruling 2):**

```
input leaf = SHA-256( 0x03 ‖ receipt_hash )
```

- `receipt_hash` is the 32 raw bytes of SPEC's receipt hash: SHA-256 over the JCS of the receipt without `sig` (`canon.receipt_hash`).
- So the input leaf attests the whole payload: `valid`, `tx`, `asof`, `issued`, `licence`, `computed_by` and the rest, not only the value.
- A receipt for an input cell carries the publisher's receipt. The verifier checks its signature and that its cell and value are the receipt's (9.1).

Section 11 gives the bytes of three cell leaves, an input leaf, a dictionary entry and a sum node, written out by hand. Vectors: `leaf/cell-*`, `leaf/input`, `leaf/dictionary`.

## 5. Functions and their places

Every function of a result is dense. Its key space is the product of its groups. Every point of that space holds exactly one cell, at an index computed from its key. A key that is not in the space has no place and is refused.

### 5.1 Groups and regular ranges

**A function's groups partition its argument names.**
- Each argument belongs to exactly one group.
- Each key position has one declared type.
- A receipt's arguments must be exactly the entry's keys, each with its declared type. Otherwise `E_ROOT_PLACE` (vectors `result/bad-argument-type`, `result/bad-missing-argument`).

**A regular range** is exactly one key position (its group's `keys` has one name, else `E_ROOT_MANIFEST`) of type number, integer, date, year or month, with `lo`, `hi` and `step`:
- **`lo` and `hi`** are values of that type, as JSON strings. **`step`** is a JSON string that passes SPEC's number check (3: canonical, no exponent; else `E_CANON_NUMBER` or `E_CANON_LIMIT`; a JSON number is `E_CANON_TYPE`, the JSON kind coming first, 3, E18). It is greater than 0, and for integer, date, year and month it is a whole number. It is counted in the type's own unit:
  - for number and integer, the value;
  - for date, days;
  - for year, years;
  - for month, months.
- **Its width** is `w = (hi − lo) / step + 1`, measured in that unit.
- **A verifier refuses the range with `E_ROOT_MANIFEST`** unless `step > 0`, the step is whole where the type needs it, `hi ≥ lo`, `(hi − lo) / step` is a whole number, and **the width `(hi − lo) / step + 1` is below 2⁶⁴ (E19;** vector `result/bad-range-too-wide`, a range of 2⁶⁴ points). Vectors `result/bad-range-0` to `result/bad-range-6` cover a negative step, a fraction, a zero step, a descending month range, a date range off its step, a year that is not one, and a date step of half a day. A `lo` or `hi` not in its type's lexical form is refused with its `E_CANON_*` code.
- **The step's own form** is checked first. Vectors: `result/bad-step-1-0`, `result/bad-step-1_0`, `result/bad-step-infinity`, `result/bad-step-nan` (`E_CANON_NUMBER`), `result/bad-step-json-number` (`E_CANON_TYPE`, E18), `result/bad-integer-step-half` (`E_ROOT_MANIFEST`), `result/bad-regular-two-keys` (`E_ROOT_MANIFEST`).
- **An argument's code** is `(a − lo) / step`. It must be a whole number in `[0, w)`. Otherwise `E_ROOT_PLACE`: vectors `result/bad-off-range` (pos 7 in 1..6) and `result/bad-between-steps` (pos 2.5).

### 5.2 Dictionaries

A key position that is not regular, or several positions together, go through a dictionary (ruling 1).

**What a dictionary is:**
- an input of the result from code to key: the list of the key tuples that occur, strictly sorted by key, with code `i` the tuple at position `i`;
- committed by its own plain tree over its entries;
- named in each manifest entry that uses it by its root, its size (`entries`, a decimal string), its key types (`types`) and its source (`from`).

**Its source (N10).** `from` is `{"function": F, "keys": [n_1, …, n_m]}`:
- `F` is an input function of the job (`E_ROOT_MANIFEST` otherwise, which a reader of one cell checks from the job; vector `result/bad-from-not-input`);
- `n_1 … n_m` are argument names of `F`, one per key position of the group, in the group's order;
- the dictionary's entries must be exactly the distinct tuples `(n_1, …, n_m)` over `F`'s cells. Only an auditor holding `F`'s pinned receipts can check that (9.6). A key set that comes from no input must be committed as an input function first, a stored list of the keys. **This has a cost (M9):** a computed key set, such as a composite key built in the calculation, needs a stored key-list function published and signed under some publisher's key, possibly the first party's own, before the result can name it. Vectors `audit/dictionary-from` and `audit/bad-dictionary-incomplete` (`E_ROOT_DICT`).
- The dictionary stays inside the entry, by the owner's ruling. The entry hash binds its root, size, types and source; the manifest root binds the entry; every top leaf of the function binds the entry hash.

**Its group** has as many keys as `types`, and as many names in `from.keys` (`E_ROOT_MANIFEST`, vector `result/bad-dictionary-keys-types`).

**Its entry leaf:**

```
dictionary entry = SHA-256( 0x04 ‖ u32le code ‖ u8 m ‖ value(key_1) ‖ … ‖ value(key_m) )
dictionary root  = MTH(entry_0, …, entry_(n−1))
```

**Key order** is compared position by position:
- numbers and integers by value;
- years and months chronologically;
- dates and instants chronologically (their canonical forms compare as strings);
- strings and blobs by the UTF-8 bytes of their canonical text (for strings this is code-point order, as SPEC orders them). For blobs, whose text is `sha:len:media`, the order is arbitrary but fixed: any fixed order serves, and this one needs no parsing;
- `false` before `true`.

**A reader fetches the whole dictionary and checks it, in this order:**
1. the entry's `entries` is at most D = 65,536 (5.6), checked with the entry before anything is fetched;
2. the fetched list has `entries` entries, and its JCS is at most 1 MiB (5.6);
3. every entry is a list of `m` values, one per type (else `E_ROOT_DICT`), and every value passes its type's lexical check (else that value's `E_CANON_*` code). This comes before any comparison, so no value is ordered before it is checked;
4. the entries are strictly ascending, which means no duplicates;
5. the root of the entries equals the entry's `root`.

Any other failure is `E_ROOT_DICT`. Vectors: `result/bad-dictionary-refused` (65,537 stated), `result/bad-dictionary-wrong-count`, `manifest/bad-dictionary-bytes`, `manifest/bad-dictionary-entry-arity`, `result/bad-dictionary-not-number` (`E_CANON_NUMBER`), `result/bad-dictionary-unsorted`, `result/bad-dictionary-root`.

**A key tuple that is not in the dictionary has no code:** `E_ROOT_PLACE` (`result/bad-not-in-dictionary`).

### 5.3 The index, parts and places

**The index.** With the groups `g_1, …, g_r` in the entry's order, widths `w_k` and codes `c_k`:

```
index = (((c_1) × w_2 + c_2) × w_3 + …) × w_r + c_r          (mixed radix, g_1 most significant)
size  = w_1 × w_2 × … × w_r                                   (at least 1)
```

The entry states `size`, and a verifier recomputes it (`E_ROOT_MANIFEST`, vector `result/bad-entry-size`). **The product of the widths, `size`, is below 2⁶⁴, which `parts < 2³²` and `part_bits ≤ 32` already require (E19).** A verifier may compute the product in 128 bits or stop at the first overflow; either way a product at or past 2⁶⁴ is `E_ROOT_MANIFEST`, checked before `size` is compared (vector `result/bad-size-product-overflow`: two ranges of 2³² + 1 points). A receipt also states the index, and the verifier compares it with its own (`E_ROOT_PLACE`, vector `result/bad-wrong-index`).

**Dense.** The function has a cell at every index, `size` cells in all. A first party with a missing cell must commit a value for it or choose other groups. A verifier cannot see a missing cell, so this is the generator's own test, not a vector: `gen_vectors.py` refuses to build an entry with 4 of 5 cells (`gen.log`).

**Parts.** With `P = 2^part_bits` (one value for the whole result, in the root object):
- part `j` of a function holds indices `[jP, min((j+1)P, size))`;
- the function has `parts = ⌈size / P⌉` parts, and `parts < 2³²`, since a part number is a `u32le` (`E_ROOT_MANIFEST`, vector `manifest/bad-parts-limit`);
- each part is one tree (6), with a part's offset in it being `index − jP`.

**Places.** The functions take places in the top tree in the job's order. A function's first part is at `base`, the sum of the parts of the functions before it. Part `j` is at top position `base + j`.

**Why no overlap check is needed:**
- Each top position holds one top leaf, which binds one entry's hash and one part number (6.3).
- An entry is found by its index in the job's function list, and its manifest path proves it is the entry at that index (5.4).
- So a cell has one function entry, one index, one part, one offset and one top position.
- A second leaf for the same key would need a second place, and the structure has none.

This holds by construction, not by a check on ranges.

### 5.4 The manifest

**The manifest is the list of entries:** one per function in the job's order, then one per output, in the job's order.

**A function's entry:**

```json
{"base": "11", "fn_hash": "2222…22", "function": "local.invalid/value", "role": "computed", "type": "number", "tree": "sum",
 "groups": [{"keys": ["pos"], "regular": {"lo": "1", "hi": "6", "step": "1"}, "type": "number"},
            {"dictionary": {"entries": "3", "from": {"function": "local.invalid/hold", "keys": ["st"]}, "root": "ca04…1e82", "types": ["number"]}, "keys": ["st"]}],
 "size": "18", "parts": "5", "sum": "7899", "abs_sum": "7899", "size_column": "local.invalid/face", "size_keys": ["pos"]}
```

- **The members and their forms are exact (5.7).** Counts are canonical decimal strings. There are no JSON numbers and no `null`. A member that does not apply is absent.
- **`tree`** is `plain` or `sum`. A sum tree's type must be `number` or `integer`, else `E_ROOT_MANIFEST` (vector `result/bad-sum-type`).
- **`sum` and `abs_sum`** (sum trees only) are the function's exact S and A over all its parts, as canonical numbers with no length limit. They are checked against the parts by 6.3 and 9.3 step 0 (N2).
- **`size_column` and `size_keys`** (sum trees, optional, both or neither) name the input function the draw by size uses, and its keys. `size_keys` are the keys of whole groups of the function, and `size_column` is an input of the job (9.1 step 2, `E_ROOT_MANIFEST`; vectors `result/bad-size-keys-unknown`, `result/bad-size-column-unknown`). 9.4 step 0 checks the rest.
- **`all_rows_traced`** (4.3, M4; the owner's name, final in 4.3.1): on an input function's entry only, optional, and then exactly the JSON `true`. It is the first party's claim that the function's committed cells are the publisher's whole stored key set as of `asof`: in words, every row the publisher had as of that time is traced. Like every member it is covered by the object's signature, through the entry hash. It is a claim and no more: only the full key set option of 9.6 tests it, and where the publisher is the first party it proves nothing (E3). `false` (a member that does not apply is absent), any other JSON value, or the member on a computed function's entry is `E_ROOT_MANIFEST`, at the form check and whatever the full key set option. Vectors `result/key-set-claim` (passes), `result/bad-key-set-claim-string`, `result/bad-key-set-claim-false-member`, `result/bad-key-set-claim-on-computed`.

**An entry's hash and the manifest root:**

```
entry hash    = SHA-256( 0x06 ‖ JCS(entry) )
manifest_root = MTH(entry hash_0, …, entry hash_(e−1))
```

**What a reader of one cell needs (ruling 5).** It takes its function's entry, its index in the job's function list (`entry_index`), and the entry's manifest path. It computes the entry hash and walks the path to `manifest_root`. It never needs the other entries. A changed entry fails its path (`E_ROOT_MANIFEST`, vector `result/bad-entry-tampered`), and so does an entry claimed at another index (`result/bad-entry-index`).

### 5.5 Outputs

**An output entry names a read of the result by a selector.** It holds no cells and no leaves:

```json
{"output": "values_st0", "reads": [{"function": "local.invalid/value", "select": {"pos": {"hi": "6", "lo": "1"}, "st": {"value": "0"}}}], "role": "output"}
```

- **`reads`** is a list of one or more reads. A read names a function of the job and selects, for each key it names, either one value (`{"value": v}`) or the points of a regular range from `lo` to `hi` (`{"lo": a, "hi": b}`). A key it does not name is read whole. **A read whose `select` is `{}` reads the whole function;** it is the only read of a function with no arguments (E1). **A non-empty `select` on a function with no arguments names a key the function does not have,** and is `E_ROOT_MANIFEST` (9.7; E15, vector `manifest/bad-select-on-no-arguments`). A reader of the whole manifest checks each read (9.7, M3): its function is one of the job's; each selected key is one of that function's keys; a `value` passes that key's lexical check; `lo` and `hi` appear only on a regular range's key, both on the range's grid, with `lo ≤ hi`. Draft 4's address text (`local.invalid/value(st: 0, pos: [1..6])`) was not defined here, so it is replaced (N14; `E_ROOT_MANIFEST`, vector `manifest/bad-output-reads-text`).
- A reader finds an output's cells by computing their places from its function's entry (5.3).
- Since every key has one place, the output can't name a cell that is not committed, and a cell read by several outputs is committed once.
- Outputs are in the manifest, and so in the job (8.3), but not in the top tree.

### 5.6 The largest dictionary, and what is refused

**D = 65,536 entries and 1 MiB (the owner's ruling, N15).** This replaces draft 4's D = 4,096.
- **By count:** an entry whose dictionary states more than 65,536 `entries` is refused by name, at commitment time and by a reader before anything is fetched: `E_ROOT_DICT`, with the function and its group named. Vector `result/bad-dictionary-refused` (65,537).
- **By bytes:** the dictionary's canonical bytes are the JCS (RFC 8785, `canon.jcs`) of the list a reader fetches: one JSON array, with one array per entry in code order, holding the entry's values as JSON strings (or `true`, `false` for a boolean). Its length in bytes must be at most 1 MiB = 1,048,576. Otherwise `E_ROOT_DICT`. Vector `manifest/bad-dictionary-bytes` (1,025 strings of 1,024 bytes, 1,054,726 bytes of JCS).
- **The two caps are separate.** 65,536 entries of the numbers 0 to 65,535 take 644,251 bytes, and 65,536 dates 983,041, both within the byte cap; long string keys or composite tuples reach the byte cap first.
- **Key-range nodes** for larger dictionaries are left for a later revision (ruling 1).

The counts behind draft 4's proposal still hold. They were counted from their own job files and committed cells, at scale 1,000 for R (`Q/draft4work/dicts.py`, `dict-groups.json`):

| model | groups that need a dictionary | largest |
|---|---|---|
| R | 13 dictionaries. The states `st`, 1,522 codes, in `df`, `g`, `parst`, `sbase`, `sbump`, `sd0` and `sd1`. The portfolio's states, 1,020. The par curve's dates, 502. The tenors, 9, twice. The composite `(j, n)` of `cntle` and `qv`, 750. | 1,522 |
| S | none: every key position is a regular integer or month range | — |
| W | none: every key position is a regular integer or month range | — |

- **The largest need is 1,522, so D = 65,536 leaves room of 43 times.** Every R dictionary is fetched whole by a reader of one cell. At 1,522 entries of one number each, that is about 15 KB of JSON.
- **No key set of R, S or W is refused.**
- **What draft 4 refused and 4.1 admits:** M2's daily Bank Rate history (13,123 dates, not on a regular grid), and R's `parst` keyed by the composite `(state, date)` (13,698 tuples). Both are within both caps.
- **What is refused:** any key set of more than 65,536 irregular tuples, or of more than 1 MiB, until key-range nodes are specified. A reader of one cell then fetches at most 1 MiB for each dictionary of its entry.

### 5.7 The exact forms of the manifest's objects and the job (N3)

**Each object has exactly the members below, in the forms given.** A missing member, any other member, a JSON number, `null`, or a form not given here is `E_ROOT_MANIFEST`, unless the table names another code. Member order does not matter, since every hash is over JCS.

| object | member | form |
|---|---|---|
| **function entry** (5.4) | `base` | count: `0` or `[1-9][0-9]*` |
| | `fn_hash` | 64 lower-case hex |
| | `function` | a function name by `canon.check_function_name` (its `E_CANON_*` code) |
| | `role` | `input` or `computed` |
| | `type` | one of the nine types of 3 |
| | `tree` | `plain` or `sum`; `sum` only with type `number` or `integer` |
| | `groups` | a list of groups; their keys are distinct, and at most 32 in all (SPEC's argument limit). An empty list is a function of no arguments, with one cell. |
| | `size` | count ≥ 1, equal to the product of the groups' widths (5.3) |
| | `parts` | count, equal to ⌈size / P⌉, and below 2³² |
| | `sum`, `abs_sum` | sum trees only, and then both: canonical numbers (3), no `-0`, **at most 300 characters** (E9, E16; vector `object/bad-sum-too-long`), and `abs_sum ≥ |sum|`, so `abs_sum ≥ 0` (M7) |
| | `all_rows_traced` | input entries only, optional: exactly the JSON `true` (5.4; 4.3, M4; named in 4.3.1) |
| | `size_column`, `size_keys` | sum trees only, both or neither: a function name, which is an input of the job (9.1 step 2; E17, vector `result/bad-size-column-computed`); a non-empty list of distinct argument names that are the keys of whole groups |
| **group, regular** (5.1) | `keys` | a list of exactly one argument name |
| | `type` | `number`, `integer`, `date`, `year` or `month` |
| | `regular` | exactly `lo`, `hi`, `step`, as JSON strings (else `E_CANON_TYPE`, E18): `lo` and `hi` by the type's lexical rule (its `E_CANON_*` code), `step` by the number check (`E_CANON_NUMBER`, `E_CANON_LIMIT`), positive, and whole except for `number` |
| **group, dictionary** (5.2) | `keys` | a list of 1 to 32 distinct argument names |
| | `dictionary` | the descriptor below |
| **dictionary descriptor** (5.2) | `entries` | count, 1 to 65,536; above 65,536 is `E_ROOT_DICT` (5.6) |
| | `root` | 64 lower-case hex |
| | `types` | a list of types of 3, one per key |
| | `from` | exactly `function` (a function name) and `keys` (argument names, one per key) |
| **output entry** (5.5) | `output` | a label: `[a-z][a-z0-9_]{0,63}` |
| | `role` | `output` |
| | `reads` | a non-empty list of `{"function", "select"}`: a function name, and an object, **possibly empty,** from argument names to `{"value"}` or `{"lo", "hi"}` |
| **job** (8.3) | `arithmetic` | `decimal34` |
| | `asof` | an instant (SPEC 3.3) |
| | `inputs_root` | 64 lower-case hex |
| | `functions` | a non-empty list of exactly `{fn_hash, name, role}`: 64 hex, a function name, `input` or `computed`. Names are distinct. Every input comes before every computed function. |
| | `outputs` | a list of distinct labels |

**Every count in this document is below 2⁶⁴,** else a form fault of its structure (`E_SCHEMA` in the object, `E_ROOT_MANIFEST` elsewhere) (E19; vector `object/bad-cells-2-64`). This covers `base`, `size`, `parts`, `entries`, `entry_index`, `index`, `part`, a dictionary's `entries`, and the object's `cells`, `entries`, `parts` and a beacon's `round`. So a first party cannot commit more than 2⁶⁴ − 1 cells in one result.

**Argument names** wherever they occur (`keys`, `size_keys`, `from.keys`, `select`) pass `canon.check_arg_name`: lowercase snake_case, at most 64 characters, not reserved. Otherwise `E_CANON_ARG_NAME` (vector `result/bad-argument-name`, `K Ω`). Since they are ASCII, the `u8` name length of 4 holds every one.

**Order of checks.** A verifier checks an entry's members and forms before it computes anything from them: the groups in order, each group's members, then its range or descriptor, then the entry's size and parts.

Vectors, one per rule: `manifest/bad-entry-member`, `manifest/bad-group-member`, `manifest/bad-dictionary-member`, `manifest/bad-output-member`, `manifest/bad-job-member`, `manifest/bad-job-duplicate-name`, `manifest/bad-job-input-after-computed`, `manifest/bad-parts-limit`, `manifest/bad-abs-sum-below-sum`, `manifest/bad-abs-sum-negative`, `result/bad-base-plus-zero`, `result/bad-regular-two-keys`, `result/bad-dictionary-keys-types`, the step vectors of 5.1, `result/bad-argument-name`, and `object/bad-part-bits` (8).

## 6. Trees

### 6.1 Plain trees

**A plain tree's root is RFC 9162 2.1.1's Merkle tree hash over its leaves in order,** with one difference: the leaves here are already hashes, so `MTH({d0}) = d0`.

```
MTH({d0})  = d0
MTH(D[n])  = SHA-256( 0x01 ‖ MTH(D[0:k]) ‖ MTH(D[k:n]) ),   k the largest power of two less than n
```

`MTH({})` is not defined. **No tree in this document is empty** (finding 14): a function has at least one cell, a part at least one leaf, a dictionary at least one entry, a manifest at least one entry, and a result at least one function. An empty one is `E_ROOT_MANIFEST` (vector `tree/bad-empty`). The one value that may cover nothing, `inputs_root` of a result with no input functions, is not a tree: 6.3 defines it.

**Inclusion proofs** are RFC 9162 2.1.3's. A verifier walks one from an index and a tree size, and fails with `E_ROOT_PATH` when the path is too short or too long, or does not reach the expected root.

### 6.2 Sum trees

**Each node of a sum tree is a triple `(h, S, A)`.** A leaf's triple is `(leaf, v, |v|)`, and two nodes combine as:

```
h = SHA-256( 0x02 ‖ h_l ‖ num(S_l) ‖ num(A_l) ‖ h_r ‖ num(S_r) ‖ num(A_r) )
S = S_l + S_r,   A = A_l + A_r                                   exactly
```

- **`num(x)`** is 3.1's encoding of the exact value, **at most 300 characters** as canonical text (E9). A combine whose `S` or `A` would pass 300 characters is `E_ROOT_SUM` (vector `tree/sum/bad-combine-past-300`).
- **`S` and `A`, wherever a verifier receives them** (a path's nodes, a part's top-leaf fields, an entry's `sum` and `abs_sum`), **are canonical numbers by 3.1: no `-0`, at most 300 characters (E9, E16).** A violation is a form fault of the structure that carries it: `E_ROOT_PATH` in a path or top leaf's fields, `E_ROOT_MANIFEST` in an entry. These are checked before any arithmetic. `num(-0)` and `num(0)` are the same bytes, so without this check a node carrying `-0` would hash as one carrying `0` (vectors `result/bad-path-minus-zero`, `audit/bad-sums-minus-zero`, `result/bad-path-S-too-long`).
- **The shape is MTH's,** and a part's root is the top triple.
- **At every combine, a verifier checks `A ≥ |S|` for each child,** exactly. Otherwise `E_ROOT_SUM`, even when the hash would be consistent (vectors `tree/sum/bad-A-below-S`, `result/bad-sibling-A-below-S`). A changed sibling `A` with `A ≥ |S|` still fails its hash (`result/bad-wrong-sibling-sum`, `E_ROOT_PATH`).
- **Sums are exact.** An implementation holds them as integers scaled by the least exponent, or as exact decimals. Rounded accumulation is not allowed, and in particular not a 28-digit default context: vector `tree/sum/34-digits` catches one.

### 6.3 The top tree

**Each part has one top leaf, which binds the part to its function's entry:**

```
plain part:  top leaf = SHA-256( 0x05 ‖ entry hash ‖ u32le j ‖ h )
sum part:    top leaf = SHA-256( 0x05 ‖ entry hash ‖ u32le j ‖ h ‖ num(S) ‖ num(A) )
root        = MTH(top leaf_0, …, top leaf_(parts−1))        in top-position order: base_f + j
inputs_root = MTH(the top leaves of the input functions)       which come first in the job
inputs_root = SHA-256("")                                      when the result has no input functions
```

- A top leaf is a sum part or a plain part according to its entry's `tree`, which the entry hash binds.
- **No input functions (N1).** A pure calculation reads no stored cell. Its `inputs_root` is SHA-256 of the empty string, `e3b0c442…b855`, as RFC 9162 gives the hash of an empty list. It is still a required member of the object and the job. Vector `result/no-inputs` (probe D14).
- A sum part's `S` and `A` are inside the top leaf.
- **The sums check (N2).** The `S` of a function's parts total its entry's `sum`, and their `A` its `abs_sum`, exactly. A verifier that holds every top leaf's fields of a function (its parts' `h`, `S` and `A`, each with its top path, or one multiproof) checks this, else `E_ROOT_SUM`. A reader of one cell does not hold them; the auditor does it before any draw that uses the sums (9.3 step 0). Vectors `audit/sums`, `audit/bad-sums` (probe F1).

## 7. Roots, in short

| root | over | in |
|---|---|---|
| a part's root | its leaves (6.1, 6.2) | its top leaf |
| `root` | all top leaves, in top position order | the root object |
| `inputs_root` | the input functions' top leaves, or SHA-256("") when there are none | the root object and the job |
| `manifest_root` | the entry hashes, in the job's order | the root object |
| a dictionary's root | its entries | the entries that use it |

## 8. The signed root object

**One object, kind `result`, with exactly these members:**

```json
{"version": "datumesh-result-roots/4.3.2", "kind": "result",
 "job": "5a4e…bd25", "manifest_root": "7ab1…807b", "root": "6259…2b5e", "inputs_root": "2a97…a062",
 "asof": "2026-12-04T00:00:00.000000Z", "issued": "2026-12-05T00:00:00.000000Z",
 "computed_by": "results.example.org#e5a4aabc22970745", "licence": "CC-BY-4.0", "arithmetic": "decimal34",
 "cells": "57", "entries": "10", "parts": "18", "part_bits": "2",
 "sig": "7bdd…d60d"}
```

| member | form and meaning |
|---|---|
| `version` | `datumesh-result-roots/4.3.2` |
| `kind` | `result`. `publish-batch` and `write-log` are reserved (8.6). |
| `job` | 64 lower-case hex: SHA-256 of the job's JCS (8.3) |
| `manifest_root`, `root`, `inputs_root` | 64 lower-case hex each (5.4, 6.3) |
| `asof` | an instant (SPEC 3.3): the instant the inputs were read at |
| `issued` | an instant: when the first party signs. The key window is checked here. `asof ≤ issued`, else `E_TIME_ORDER`, as in SPEC's receipts (vector `object/bad-issued-before-asof`). |
| `computed_by` | `host#key-id`, as in a receipt |
| `licence` | one licence by SPEC 8.1 and 8.5 (8.4) |
| `arithmetic` | `decimal34`, the only committed arithmetic (ruling 8) |
| `cells` | count ≥ 1, below 2⁶⁴ like every count (5.7, E19; vector `object/bad-cells-2-64`): the number of cells of input and computed functions, Σ `size`. A reader of one cell cannot check it; a reader of the whole manifest does (9.7, vector `object/bad-cells`). |
| `entries` | count ≥ 1: the number of manifest entries, functions and outputs |
| `parts` | count ≥ 1: the number of top leaves |
| `part_bits` | count, `0 ≤ part_bits ≤ 32`: `log₂ P` (vector `object/bad-part-bits`) |
| `sig` | 128 lower-case hex, as SPEC's `check_hex(sig, 128)`: Ed25519 by SPEC 10.1 step 6's strict rules, of `payload` (8.1) (vectors `object/bad-sig-upper-case`, `object/bad-signed-id-hex`) |
| `beacon` | optional: exactly `{"chain": <64 lower-case hex>, "round": <count>}` (8.5; vectors `object/beacon`, `object/bad-beacon-number`) |
| `time` | optional: exactly `{"rfc3161": [<base64 DER>, …]}`, a list of at least one non-empty standard base64 string (RFC 4648 4, with padding) (8.5; vectors `object/bad-time-members`, `object/bad-time-not-list`) |

**The members and forms are exact.** Any other member, a missing one, a JSON number, `null`, or a value not in the form above is `E_SCHEMA`. Vectors: `object/bad-extra-member`, `object/bad-json-number`, `object/bad-null`, `object/bad-binary64`, and those named in the table.

### 8.1 The id

**Let `payload` be the JCS bytes of the object with `sig` and `time` removed (E8).** Then:
- **the id** is SHA-256(`payload`): 32 bytes, written as 64 lower-case hex wherever an id is written;
- **`sig`** is the Ed25519 signature (SPEC 8.3's: pure Ed25519, no context, no prehash) **of `payload`**, so the signed bytes are exactly the hashed bytes, as in SPEC 8.3. A signature over the id's 64-character hex is refused, `E_SIGNATURE` (vector `object/bad-signed-id-hex`);
- **a time token stamps the id's 32 bytes:** its `messageImprint` has `hashAlgorithm` SHA-256 and `hashedMessage` = SHA-256(id), that is SHA-256(SHA-256(`payload`)). It never stamps the hex.

Of the members left out and kept in:
- `beacon` is inside the id, so "not before" holds.
- `time` is outside it, because it is evidence over the id.
- `sig` is outside it, as in SPEC 8.3.
- **Late signing with the same key gives the same id** (finding 15).

### 8.2 Keys, signature and time (ruling 6)

**A verifier checks the object in this order:**
1. **The members and their forms**, as above (`E_SCHEMA`), then `asof ≤ issued` (`E_TIME_ORDER`).
2. **The key.** It obtains the key document of the host `computed_by` names by SPEC 9.3, else `E_KEY_UNAVAILABLE` (or `E_KEY_DOC` when the document is malformed), and finds the key in it, else `E_KEY_UNKNOWN` (E11; vector `object/bad-key-document-missing`). For an input's publisher the same codes arise inside SPEC 10.1 and are reported as causes under `E_ROOT_INPUT` (9.1 step 7, E7).
3. **The key window,** checked at `issued`: `valid_from ≤ issued`, and `issued < valid_to` when the key has one. Otherwise `E_KEY_NOT_VALID` (vector `object/bad-key-window`).
4. **The signature** of `payload` (8.1), by the key, else `E_SIGNATURE` (vector `object/bad-signature`).
5. **The time token, when the key has `valid_to`.** Otherwise `time` is checked for its form only.
   - **The rule.** The object must carry `time.rfc3161`, and at least one of its tokens must pass. A token passes when:
     - its `messageImprint` is SHA-256 over the id's 32 bytes (8.1);
     - its signer chains to a TSA certificate in the verifier's configured trust list;
     - that certificate is valid at the token's `genTime`;
     - `issued ≤ genTime < valid_to`.
     
     No nonce is required. One passing token suffices. Otherwise `E_ROOT_TIME`.
   - **The interim rule of draft 4.1.** There are no token vectors yet, so no verifier can be shown to apply the rule alike. **Until they exist, a verifier, the Rust one included, refuses every object whose key has `valid_to`, with `E_ROOT_TIME`,** token or not. **This includes a key whose `valid_to` is far in the future (E10).** It is not a slip: any `valid_to` means the key may be revoked before it, and until token vectors exist no verifier can show it checks the token alike. A first party that wants its roots verified now signs with a key that has no `valid_to`. Vectors `object/bad-revoked-no-token`, `object/bad-revoked-garbage-token` (probe D4) and `object/bad-revoked-far-future` (`valid_to` in 2099).
   - **The token vectors come in a later draft,** made offline with a throwaway test CA (8.5).

The rule is new for roots; receipts do not need a token today. It stops a thief of a revoked key from backdating `issued` on a forged root.

**After a rotation,** a root object signed again under a new key has a new `computed_by` and so a new id. Anything that names a root object names the id as it was issued.

### 8.3 The job (ruling 3)

**The job is what was asked:**

```json
{"arithmetic": "decimal34", "asof": "2026-12-04T00:00:00.000000Z", "inputs_root": "2a97…a062",
 "functions": [{"fn_hash": "531f…508b", "name": "local.invalid/face", "role": "input"}, …],
 "outputs": ["kr", "values_st0"]}
```

- **Its members and forms are exact (5.7).**
- **`functions`** lists every input and computed function, inputs first, in the order of the manifest and the top tree. A function's position in the list is its `entry_index`. Names are distinct.
- **`job`** in the root object is SHA-256 of the job's JCS. A verifier holds the job, checks its hash, and takes the entry index from it (`E_ROOT_MANIFEST`, vector `object/bad-job`).
- **The job agrees with the object and the entries (N4).** The job's `asof`, `arithmetic` and `inputs_root` equal the object's. At `entry_index`, the job's `name`, `fn_hash` and `role` equal the entry's. Otherwise `E_ROOT_MANIFEST` (vectors `result/bad-job-asof`, `result/bad-job-inputs-root`, `result/bad-job-fn-hash`, `result/bad-job-role`).
- **One host, one job, one commitment (N5).** Two root objects from one host (the host of `computed_by`) with one `job` and a different `root` or a different `manifest_root` are a fault, `E_ROOT_JOB` (vectors `object/bad-two-roots-one-job`, `object/bad-two-manifests-one-job`). An auditor or a monitor that sees both holds proof of equivocation, signed twice.
  - The manifest is in the fault because outputs are not in the top tree: one root can carry two manifests that read different cells.
  - Two hosts that compute one job may differ, since `part_bits` and the groups are each host's choice. That is not a fault (vector `object/two-hosts-one-job`).

### 8.4 Licence (ruling 4)

**The object's `licence` is SPEC 8.5's,** computed by `canon.inherit_licence` from every input receipt's licence, the declarations, the result's function name, `issued`, and the first party's own licence. **The result's function name is the `name` of the last entry of the job's `functions` list (5.7),** which is the last computed function, the one the job is run to produce. It matters only for a restricted input: it picks the declarations that apply. With open inputs, or none, the licence does not depend on it (E2). **The declarations are those in the key document of the host of that function's namespace** (SPEC 9.2), as in SPEC 10.3's entitlement check. They are not the first party's, unless it is that host, and never the restricted input's publisher's. A verifier that cannot fetch that document cannot recompute the licence: `E_KEY_UNAVAILABLE` (E6; vectors `object/licence-declared-by-namespace-host`, verified with `CC-BY-NC-4.0`, and `object/bad-licence-declared-by-first-party-only`, `E_ROOT_LICENCE`).
- Its refusals stand. Two different restricted licences (`restricted_conflict`), a share-alike mix, or a restricted input without a declaration give no licence.
- **With no licence, no root object is formed:** `E_ROOT_LICENCE` (vector `object/bad-licence-restricted-conflict`).
- A result with no input functions carries the first party's own licence, as SPEC 8.5 gives it (vector `result/no-inputs`, `CC0-1.0`).
- Only an auditor who holds the input receipts (9.6) can recompute the licence. A reader of one cell takes it as signed.

### 8.5 Time evidence

**"Not after."** RFC 3161 tokens over the id travel in `time.rfc3161`, a list of base64 DER tokens. The imprint is SHA-256 over the id's 32 bytes (8.1, 8.2 step 5). Several TSAs may be used; one passing token suffices.
- **Trust** is the verifier's configured list of TSA certificates. This document names none. Two verifiers with the same list reach the same result.
- **Test vectors need no outside service.** `openssl ts -reply` with a throwaway test CA makes tokens offline. A later draft adds four: a good token; `genTime` at `valid_to`; an imprint over the id's hex text instead of its 32 bytes (the wrong form a verifier must refuse, E8); a token from a CA not in the list. **They are not in 4.2** (E10): until they come, in a later draft, the interim rule of 8.2 step 5 applies.

**"Not before."** `beacon` holds a public randomness round, such as drand's chain `52db9ba7…e971` and its round number, that was published before the object was formed. It lies inside the id.

**The audit seed comes from neither.** It is the auditor's nonce (9.2).

### 8.6 The family: shared rules and reserved kinds (ruling 7)

**`publish-batch` and `write-log` leave this document** for the batch-root document. Their `kind` values are reserved here. A root object of any kind follows these shared rules:
- the trees of 6.1 and 6.2;
- **one grammar, one first byte** (3.2), with a new grammar taking a reserved byte;
- exact members per kind, with `E_SCHEMA` for any other;
- counts as decimal strings, no `null`;
- the id without `sig` and `time`;
- the signature, key window and time rule of 8.2.

## 9. Receipts, verification and audits

### 9.1 A receipt for one cell, and its verification

**A receipt is a JSON object with exactly these members:**
- `function`, `args` (a list of `{"name", "type", "value"}`), `type` and `value`: the cell;
- `receipt`: for an input cell, and only for one, the publisher's signed receipt;
- `entry`, `entry_index` (a count) and `manifest_path` (hex hashes): the function's entry and its proof;
- `index` and `part` (counts), and `part_path`: sibling hashes, or for a sum part the siblings' `{"h", "S", "A"}`;
- `part_sums`: for a sum part, and only for one, the part's `{"S", "A"}`;
- `top_path`: hex hashes.

A receipt not of this form is `E_ROOT_PATH`: its members are checked after step 1, `receipt` at step 7 once the entry gives the role, and `part_sums` and the paths at step 8. So an input cell without its `receipt` is refused, not a crash (vector `result/bad-input-receipt-missing`, probe C3).

**The verifier holds the root object, the key documents, the job, and the dictionaries its entry names.** It performs these steps in order, and stops at the first failure with its code. It never computes from a value before that value's form is checked.

| step | check | code |
|---|---|---|
| 0 | the root object, by 8.2 | `E_SCHEMA`, `E_TIME_ORDER`, `E_KEY_UNAVAILABLE`, `E_KEY_DOC`, `E_KEY_UNKNOWN`, `E_KEY_NOT_VALID`, `E_SIGNATURE`, `E_ROOT_TIME` |
| 1 | the job's form (5.7); SHA-256(JCS(job)) is the object's `job`; the job's `asof`, `arithmetic` and `inputs_root` are the object's; when the job has no input function, `inputs_root` is SHA-256 of the empty string (6.3, M6) | `E_ROOT_MANIFEST` |
| 2 | the function is in the job, at `entry_index`; the entry's form (5.7), including each range and descriptor (5.1, 5.2), its size and its parts; the entry names the same function and type; the job's `fn_hash` and `role` at `entry_index` are the entry's; each dictionary's `from` and the `size_column` name inputs of the job | `E_ROOT_MANIFEST`, `E_ROOT_DICT` (a descriptor past D), `E_CANON_*` |
| 3 | the entry's hash walks its manifest path, at `entry_index` of `entries`, to `manifest_root` | `E_ROOT_MANIFEST` |
| 4 | every argument and the value pass their lexical checks (3) | `E_CANON_*` |
| 5 | the arguments are exactly the entry's keys with their types; each dictionary checks (5.2); each code is in range | `E_ROOT_PLACE`, `E_ROOT_DICT`, `E_CANON_*` |
| 6 | the computed index equals `index`, and `part` equals ⌊index / P⌋ (N12) | `E_ROOT_PLACE` |
| 7 | for an input cell, in this order: the publisher's receipt verifies by SPEC 10.1 through step 6 against its publisher's key document; **otherwise `E_ROOT_INPUT`, with the code SPEC 10.1 gives as its cause** (E7); it is not a withdrawal, since a withdrawn cell has no value as of its `asof` and a first party must not commit one (M2, `E_ROOT_PATH`); its `cell.ns + "/" + cell.fn` is the entry's `function` and its `cell.fn_hash` is the entry's `fn_hash` (M1, `E_ROOT_INPUT`); its arguments, type and value are the cell's (`E_ROOT_PATH`); its `asof` is at or before the result's `asof`, so its `tx` is too (SPEC's `tx ≤ asof`) (N6, `E_ROOT_INPUT`); and its `issued` is at or before the result's `issued` (M5, `E_TIME_ORDER`) | `E_ROOT_INPUT` (with a cause), `E_ROOT_PATH`, `E_TIME_ORDER` |
| 8 | the leaf (4) walks the part path at offset `index − jP`, in a part of `min(P, size − jP)` leaves, to the part's root. In a sum part it checks `A ≥ |S|` at each combine, and that the top triple's S and A are `part_sums`. | `E_ROOT_PATH`, `E_ROOT_SUM` |
| 9 | the top leaf (6.3) walks the top path at `base + j`, in a tree of `parts` leaves, to the object's `root` | `E_ROOT_PATH` |

Draft 4's steps 4 to 6 are now steps 2, 5 and 6: an entry's ranges, size and parts are part of its form, so they are checked before its manifest path is walked.

**What a reader of one cell cannot see,** and who checks it:
- whether a stored function is declared an input (the 9.6 auditor);
- whether a dictionary is its source's whole key set (the 9.6 auditor);
- whether an input's receipt is the one valid at `asof`, rather than an earlier one superseded before it (the 9.6 auditor, with the pinned inputs);
- `cells` and the sums of a function's parts (9.7, 9.3 step 0).

**Vectors:**
- `result/example` gives a receipt for every one of its 57 cells; `result/no-inputs` for each of its 11.
- The must-fail vectors, each with its code:

| vector | code |
|---|---|
| `result/bad-wrong-value` | `E_ROOT_PATH` |
| `result/bad-wrong-sibling-sum` | `E_ROOT_PATH` |
| `result/bad-sibling-A-below-S` | `E_ROOT_SUM` |
| `result/bad-off-range` | `E_ROOT_PLACE` |
| `result/bad-between-steps` | `E_ROOT_PLACE` |
| `result/bad-not-in-dictionary` | `E_ROOT_PLACE` |
| `result/bad-argument-type` | `E_ROOT_PLACE` |
| `result/bad-missing-argument` | `E_ROOT_PLACE` |
| `result/bad-wrong-index` | `E_ROOT_PLACE` |
| `result/bad-wrong-part` | `E_ROOT_PLACE` |
| `result/bad-wrong-top-path` | `E_ROOT_PATH` |
| `result/bad-entry-size` | `E_ROOT_MANIFEST` |
| `result/bad-entry-tampered` | `E_ROOT_MANIFEST` |
| `result/bad-entry-index` | `E_ROOT_MANIFEST` |
| `result/bad-input-receipt-tampered` (E7) | `E_ROOT_INPUT`, cause `E_SIGNATURE` |
| `result/bad-input-key-document-missing` (E7, E11) | `E_ROOT_INPUT`, cause `E_KEY_UNAVAILABLE` |
| `result/bad-input-receipt-time-order` (E7) | `E_ROOT_INPUT`, cause `E_TIME_ORDER` |
| `result/bad-input-value-not-receipt` | `E_ROOT_PATH` |
| `result/bad-input-receipt-missing` | `E_ROOT_PATH` |
| `result/bad-input-after-asof` | `E_ROOT_INPUT` |
| `result/bad-input-other-fn-hash` (M1) | `E_ROOT_INPUT` |
| `result/bad-input-withdrawn` (M2) | `E_ROOT_PATH` |
| `result/bad-input-issued-after-result` (M5) | `E_TIME_ORDER` |
| `result/bad-no-inputs-root` (M6) | `E_ROOT_MANIFEST` |
| `result/bad-path-S-too-long` (E9), `result/bad-path-minus-zero` (E16) | `E_ROOT_PATH` |
| `result/bad-dictionary-unsorted` | `E_ROOT_DICT` |
| `result/bad-dictionary-root` | `E_ROOT_DICT` |
| `result/bad-dictionary-wrong-count` | `E_ROOT_DICT` |
| `result/bad-dictionary-refused` | `E_ROOT_DICT` |
| `result/bad-dictionary-not-number` | `E_CANON_NUMBER` |
| `result/bad-job-asof`, `bad-job-inputs-root`, `bad-job-fn-hash`, `bad-job-role` | `E_ROOT_MANIFEST` |
| `result/bad-base-plus-zero`, `bad-regular-two-keys`, `bad-dictionary-keys-types`, `bad-sum-type`, `bad-integer-step-half`, `bad-from-not-input`, `bad-size-column-unknown`, `bad-size-column-computed` (E17), `bad-size-keys-unknown` | `E_ROOT_MANIFEST` |
| `result/bad-step-json-number` (E18) | `E_CANON_TYPE` |
| `result/bad-step-1-0`, `bad-step-1_0`, `bad-step-infinity`, `bad-step-nan` | `E_CANON_NUMBER` |
| `result/bad-argument-name` | `E_CANON_ARG_NAME` |
| `object/bad-root` | `E_ROOT_PATH` |

  **How a cause is written (E7):** a vector's `expect` gains `"cause": "<code>"` beside `"code"`, and a verifier reports both. It is the only place a cause is required; a vector with no `cause` expects none.

  The other object vectors are in 8 and 8.2. Each `result/bad-*` vector that changes the entry, the job or the object is a whole result built with that change and signed again, so that only the change is wrong.

### 9.2 The nonce, and the draw by cell (ruling 3)

**The seed of an audit is the auditor's own nonce:**
- 32 bytes the auditor draws from a cryptographic random source;
- drawn after it holds the signed root object;
- used for one audit only;
- sent to the first party only after that object was received.

Every draw is derived from the nonce and the object's id:

```
u(label) = BE-integer( SHA-256( nonce ‖ id ‖ UTF-8(label) ) )
```

The id binds the draw to the object the auditor holds. A first party that hands over another object for the same job has made two roots for one job (8.3).

**The draw by cell.** For a function `f`, the draw takes `x_t = u(f ‖ "#" ‖ decimal t) mod size_f`, for `t = 0, 1, 2, …`.
- An index already drawn is skipped.
- The draw stops at `n` distinct indices, or after `50n` tries.
- **`tries`** is the number of labels used, `t = 0 … tries − 1`; the draw stops at the first `t` that brings it to `n` distinct indices, or at `tries = 50n`. An audit report states the indices and `tries`, and a checker of the report recomputes both (E14). `n ≤ size_f`; for `n ≥ size_f` the auditor checks every cell, which is not a draw (vector `audit/draw-by-cell-n-equals-size`).
- A cell named by an output may be checked in addition. It is not skipped by the draw.
- **A refusal to hand over a drawn cell counts as a misstated cell.**
- Vector `audit/draw-by-cell` (its `tries`, 7, is checked).

**No bound is claimed for a seed the first party could influence:** its own nonce, a nonce it saw before signing, or a public value it could wait for. A seed from a public log, the mesh's own root log, is reserved for a later revision.

### 9.3 The draw by committed value

In a sum function, the draw picks cells in proportion to their committed magnitude. This is monetary-unit sampling.

**Step 0, the sums (N2).** Before any value or size draw, the auditor fetches the function's entry with its manifest path, and every part's top-leaf fields `(h, S, A)` with their top paths (or one multiproof). It checks each top path to `root` (`E_ROOT_PATH`), `A ≥ |S|` for each part, and that the parts' `S` total the entry's `sum` and their `A` its `abs_sum`, exactly (`E_ROOT_SUM`). The top-leaf fields' `S` and `A` are first checked for their form (6.2: no `-0`, at most 300 characters, `E_ROOT_PATH`), and a total that would pass 300 characters is `E_ROOT_SUM` (E9, E16). It does the same for the size column before a size draw. Without this step, an entry that states `abs_sum` below the true total is never drawn in its last parts, which is where an overstatement would be put. Vectors `audit/sums`, `audit/bad-sums` (probe F1: `sum` and `abs_sum` re-signed as 1, while all 18 cells still verify).

**The drawn cell (E13)** for `t` is the first cell `c`, in index order, with `x < Σ_{i ≤ c} |v_i|`, where `x = u(f ‖ "#value#" ‖ decimal t) / 2^256 × A_f`, exactly, as a rational (`A_f` the entry's `abs_sum`). A cell with `v = 0` is never drawn. **An auditor finds it by the walk:** the first part whose running total of `A` passes `x`, then, with `x` reduced by the `A` of the parts before it, down the part's tree, left when `x < A_left`, else `x = x − A_left` and right. The two give the same cell (5.3, 6.1, 6.2), and an auditor that holds every cell may use the running total instead. An `x` exactly on a boundary goes to the later cell in both.

```
x = u(f ‖ "#value#" ‖ decimal t) / 2^256 × A_f            exact, as a rational; A_f the entry's abs_sum
take the first part whose running total of A passes x (parts in order, by their A in the top leaves); subtract the A of the parts before it
walk down the part's tree: go left if x < A_left, else x = x − A_left and go right
```

- Each cell is reached with probability `|v| / A_f`.
- The walk reads the children's `(h, S, A)` from the first party. The drawn cell is then verified by 9.1, so a node that lied about `A` fails.
- Vector `audit/draw-by-value`, which includes step 0; and `audit/draw-by-value-zeros-between` (E13), over cells with zeros between them and a first part that is all zero, where the walk and the running total give the same cells and no zero cell is drawn.

**When `A_f` is 0, after step 0, there is no value draw (E12).** The auditor draws by cell (9.2) instead, with the same `n`, under 9.2's labels, and its report says that it did. The bound for that function is 9.5's by cell. The same holds for 9.4 when the size column's `A` is 0. It is not a fault of the first party, so there is no code: a function whose values are all zero is valid. A draw by cell still reaches cells at random and verifies each by 9.1, so a nonzero cell committed under a zero `A` is caught. Vector `audit/draw-by-value-all-zero`.

### 9.4 The draw by size

**For a sum function `f` with a size column.** Let `K` be `size_keys`.

0. **The checks (N9).** The auditor fetches the size column's entry with its manifest path, and checks, else `E_ROOT_MANIFEST`:
   - it is the entry of the function `size_column` names, and that function is an input with a sum tree;
   - `K` is the set of keys of whole groups of `f`, and of whole groups of the size column;
   - those groups are equal in both entries: the same keys, types and ranges, or the same dictionary descriptor (root, size, types, source).
   
   Then it does 9.3 step 0 for both functions (`E_ROOT_SUM`). Vectors `audit/bad-size-keys` (`K` is a group of `f` but not a key of the size column, probe F2), `audit/bad-size-column-plain` (probe F3).
1. (When `A_size` is 0, see 9.3.) Walk the size column's sum tree by `x = u(f ‖ "#size#" ‖ decimal t) / 2^256 × A_size`, as in 9.3, to a size cell. Its index, split by 5.3 over the size column's groups, gives the codes of `K`'s groups.
2. The candidates are the function's cells with those codes in `K`'s groups. Because the function is dense, they are exactly the points of its other groups, and their number is `size_f / Π (widths of K's groups)`.
3. Take the candidate with code `c = u(f ‖ "#size#" ‖ decimal t ‖ "#row") mod (their number)`, split by 5.3 over the other groups in the entry's order. **Combine all the groups' codes by 5.3, in `f`'s group order,** to the cell's index. Nothing assumes where `K` sits among the groups.

**In vector `audit/draw-by-size`, `K` is not the last group:** `value` is keyed `[pos, st]` and `face` by `pos`, so a drawn cell's index is `code(pos) × 3 + code(st)`. Draft 4's script assumed `K` last; the verifier now computes the index from `size_keys` by 5.3 (probe F4).

### 9.5 What an audit proves, with the nonce

The bounds below hold when the seed is a nonce as 9.2 requires. Then the drawn indices are independent of everything the first party fixed in the signed object. Let `p(n, α) = 1 − α^(1/n)`. At α = 5%, that is 13.9% at n = 20, 5.8% at 50, 2.95% at 100 and 0.99% at 300.

**By cell (9.2).**
- If a share `q` of a function's cells are misstated, `n` distinct draws all miss them with probability at most `(1 − q)^n`.
- With confidence `1 − α`, after `n` draws find nothing, `q < p(n, α)`.
- This covers understated, overstated and zero values alike.
- With a seed the first party can grind over `k` variants, the miss chance becomes `1 − (1 − (1 − q)^n)^k`. That is why no bound is claimed for such a seed.

**By committed value (9.3), for overstatement only.**
- If the committed values overstate the true ones by `D` in total, each draw lands on an overstated cell with probability at least `D / A_f`.
- With confidence `1 − α`, `D < p(n, α) · A_f`.
- It bounds nothing about understatement.

**By size (9.4), monetary-unit sampling.**
- If the positions whose cells are misstated hold a share `s` of `A_size`, with confidence `1 − α` after `n` clean draws, `s < p(n, α)`.
- When only part of a position's cells are misstated, multiply `s` by that share, because of 9.4's uniform choice.
- The draws needed are `n = ⌈ln α / ln(1 − s)⌉` (vector `audit/bound`):

| confidence | share of total size | draws needed |
|---|---|---|
| 95% | 1% | 299 |
| 95% | 0.1% | 2,995 |
| 99% | 1% | 459 |
| 99% | 0.1% | 4,603 |

**An audit pairs the value draw with a cell draw or a size draw,** because the value draw alone can't bound understatement.

**Functions in full.** An auditor may instead recompute a function and rebuild its parts' roots. Equal top leaves prove every cell.

**What a draw leaves unchecked:**
- an isolated wrong cell not drawn, unless a checked cell depends on it;
- errors common to both parties, so the auditor's evaluator must be independent.

### 9.6 Inputs

An auditor who holds the pinned inputs, the signed receipts valid at `asof`, rebuilds every input function's leaves from the receipt hashes, and with them `inputs_root`.
- Equal roots prove the first party committed to exactly those signed receipts, size columns included.
- That its outputs came from them is checked by recomputing, in full or by draw.
- **Every stored function the calculation reads is an input (N6).** The auditor's own recomputation knows which stored functions it reads. Each must be in the job with role `input` and the same `fn_hash`, else `E_ROOT_INPUT`. A stored function declared `computed` carries no receipt, so ruling 2's binding would rest on the first party's word. A reader of one cell cannot see this. Vectors `audit/inputs-declared`, `audit/bad-stored-as-computed` (probe C1).
- **Every dictionary is its source's key set (N10),** except a dictionary of an input that names that input itself, below. For each dictionary, the distinct tuples of `from.keys` over the cells of `from.function`, with the dictionary's types, must be exactly its entries, else `E_ROOT_DICT`. Vectors `audit/dictionary-from`, `audit/bad-dictionary-incomplete`.
- **An input's key set (M4, the owner's ruling of 13 Dec 2026, 4.3).** By default an input's key set is the first party's declared selection, and section 1 claims no more for it. A dictionary of an input that names that input itself is legal: comparing it with the committed cells would compare it with itself, so no check is made of its completeness.
  - **The count is fixed.** The number of cells committed for each input function is its entry's `size`: the product of its groups' widths, recomputed by every verifier (5.3), with a cell at every index. The entry hash binds `size`, the manifest root binds the entry hash, and the signature binds the manifest root (5.4, 8). The object's `cells` is the sum of the sizes (9.7).
  - **Deeper levels are not counted.** What an input was computed from is fixed by that input's own receipt. A result does not walk it or count it.
- **The full key set option (4.3).** It belongs to the audit: whoever checks turns it on, and nothing in the object records whether it was run. With it on, for every input function, the auditor obtains the publisher's whole stored key set of that function as of `asof` from the mesh, not from the first party (for example by a slice read). Call it K.
  - An input whose entry carries `all_rows_traced` (5.4) must commit exactly K: every row the publisher had as of `asof` is traced. **When the input's publisher is the first party, the claim is never tested** (4.3.1): it is reported as `first party`, true or false, since the first party can make its own key set anything it likes (E3).
  - An input without it must commit exactly the keys of K that lie inside its regular groups' ranges. **A regular group narrows the set by its range; a dictionary group does not narrow it** (4.3.2, as 4.3). In plain words: with the option on, an input without the claim must hold every row the publisher stores within its ranges. If its dictionary leaves out a value the publisher stores there, it is refused; if it commits a key the publisher does not store, it is refused too.
  - Otherwise `E_ROOT_DICT`.

  With the option off, none of this is tested, and `all_rows_traced` is accepted as the first party's claim. A verifier that reports on a claim says which it is: not tested, tested, or made by the first party (the vectors' `claim`: `not tested`, `tested`, `first party`). With the option off every claim is `not tested`. With it on, a claim on a first party input is `first party` and is never tested, whether it is true or false: the key set is the first party's declared selection, as in every other case (E3). In the vectors' input the option is `options.full_key_set`; the name of a command's flag is not this document's. Vectors: `audit/key-set-option-off` and `audit/bad-key-set-dictionary-incomplete` (a self-named dictionary that leaves out a stored key, off and on), `audit/key-set-dictionary-complete`, `audit/key-set-selection-by-range`, `audit/bad-key-set-not-stored`, `audit/key-set-claim`, `audit/bad-key-set-claim-false`, `audit/key-set-claim-option-off`, `audit/key-set-claim-first-party`, `audit/key-set-claim-first-party-false`.
- **Only the full key set check speaks of a whole book.** A root checked without it says nothing about whether rows were left out.
- **Keep the original receipts (M5).** When a publisher rotates its key, rows never given out are issued again under the new key (the 30 Nov ruling Q5). A receipt issued again has a new hash, and no longer matches the committed input leaf. So whoever audits must keep the original receipt bytes.
- **The receipt hashes are a column (the owner's ruling).** A runtime keeps each input cell's receipt hash in a column beside its input columns, written once when the receipt is stored. The mesh holds each receipt's hash, so building the input leaves re-reads and re-hashes no receipt (10). The auditor, who does not trust that column, rebuilds it from the receipts it holds.

### 9.7 The manifest in full

A reader that holds every entry (the whole manifest) and the job checks what a reader of one cell cannot, else `E_ROOT_MANIFEST`:
- the entries number `entries`; the first ones are the job's functions in order (each by 5.7 and step 2 of 9.1), and the rest are its outputs in order (5.5);
- their hashes give `manifest_root`;
- each function's `base` is the sum of the parts before it; the parts total the object's `parts`, and the sizes total its `cells` (vector `object/bad-cells`, probe D13);
- each output's reads, by 5.5 (M3). A read whose `select` is `{}` reads the whole function and has nothing to check but its function (E1); a non-empty one on a function with no arguments is `E_ROOT_MANIFEST` (E15). Vectors `manifest/bad-select-on-no-arguments`, `object/bad-output-unknown-function`, `object/bad-output-unknown-key`, `object/bad-output-range-on-dictionary`.

With every top leaf too, it checks `root`, and `inputs_root` by 6.3 (`E_ROOT_PATH`). `result/example` and `result/no-inputs` are checked this way.

## 10. Costs (informative)

**Where the receipt hashes live (the owner's ruling).** The receipt hashes are kept in a column beside the input columns, written once, when each receipt is stored. The mesh holds each receipt's hash, so building a root re-reads and re-hashes no receipt: it reads the hash column as it reads the value columns. Draft 4 described them as streamed from the receipts at commitment time; that is now only how the column is first filled, or how an auditor rebuilds it (9.6).

**The one-time cost of filling the column, at R scale 1,000.** R reads 3,010,846 stored cells. The cost was measured with a small Rust tool, `prop/u/rh`, built offline with `serde_json 1.0.154` and `sha2 0.11.1`. For each line it parses the receipt, drops `sig`, writes JCS, hashes it, makes the input leaf, and folds the leaf into a running digest.
- The tool holds no list of leaves: one receipt and one leaf at a time.
- Its hashes equal `canon.receipt_hash` on the samples checked.
- The digest was the same in all 5 runs.

**Method:** 5 runs of each pass, alternated, single-threaded, in a container with no network, on a 6-core host at load 13.7–15.5:

| pass | input | median | range | peak memory |
|---|---|---|---|---|
| values only: parse each publish line | `publish.jsonl`, 523,612,637 bytes, 3,010,858 lines | 9.30 s | 8.13–11.92 s | 5.8 MB |
| receipt hashes: parse, JCS, SHA-256, input leaf | `receipts.jsonl`, 1,851,588,175 bytes, 3,010,846 receipts | 37.82 s | 36.75–53.15 s | 6.1 MB |

- **Time, once per receipt:** about 28.5 s more on one thread, about 9.5 µs per receipt, paid when the column is written. Split by input, it divides by the number of threads, as U's loader does. Each later root pays none of it.
- **Bytes read, once:** 1.33 GB more, because a signed receipt is 3.5 times a publish line. Each later root reads 32 bytes per input cell from the column instead.
- **Bytes held:** none more. Memory stays flat at about 6 MB, since the leaves go into the tree's stack of at most ⌈log₂ P⌉ pending nodes per part.
- **Bytes stored:** 32 bytes per input cell, 96.3 MB at R scale 1,000. With that column, the load from binary columns needs no receipts.

**The column, measured (draft 4.1).** `rh` gained two passes: `column` writes each receipt's 32-byte hash to the column, and `fromcol` reads the column back, makes each input leaf `SHA-256(0x03 || h)` and folds it. Method as above: 5 rounds of the three passes, alternated, single-threaded, in a container with no network. Load was 1.03–1.61 for rounds 1 and 2 and 2.16–8.30 for rounds 3 to 5, when another session's build ran on the host.

| pass | reads | median | range | peak memory |
|---|---|---|---|---|
| values only, as above | `publish.jsonl`, 523,612,637 bytes | 9.21 s | 7.99–9.73 s | 5.9 MB |
| fill the column: parse, JCS, SHA-256, write 32 bytes | `receipts.jsonl`, 1,851,588,175 bytes | 41.84 s | 38.87–42.95 s | 9.9 MB |
| a root's input leaves from the column | the column, 96,347,072 bytes | 2.68 s | 2.64–2.87 s | 5.7 MB |

- The column is exactly 32 × 3,010,846 bytes.
- The digest over the input leaves from the column equals the digest from the receipts, in every run and in a separate receipts pass.
- So filling the column costs about what streaming did (13.9 µs per receipt, write included), once. Each later root reads 96.3 MB and spends 2.68 s on the input leaves, against 37.82 s streamed from the receipts: about 14 times less.

The commitment's other costs, at draft 4's leaf bytes, are measured in U after review.

## 11. Bytes written by hand

These six preimages are written out field by field. `verify_vectors.py` reads each block below from this file, takes the hex before each `#`, and checks that its SHA-256 equals the hash it computes itself from the vector's input. The leaf hash follows each block.

`leaf/cell-number`: `local.invalid/value(pos: 17, st: 0) = 100.5`

```hand leaf/cell-number
00                                      # first byte: a result cell
1300                                    # u16le 19, the length of the name
6c6f63616c2e696e76616c69642f76616c7565  # "local.invalid/value"
02                                      # u8 2 arguments, in name order
03706f73                                # u8 3, "pos"
081100000000000000                      # 0x08, i64le 17
027374                                  # u8 2, "st"
080000000000000000                      # 0x08, i64le 0
01ed030000000000000000000000000000ff    # the value 100.5 = 1005 x 10^-1: form 1, c as 16 bytes, e = -1 as i8
```

leaf `537314c9285c72702ec0346b8910756b39c8d644df0e006809a71a364dc7c59d`

`leaf/cell-string-date`: `rates.example.org/par(tenor: "10Y", date: 2024-11-21) = 4.31`

```hand leaf/cell-string-date
00                                          # first byte: a result cell
1500                                        # u16le 21
72617465732e6578616d706c652e6f72672f706172  # "rates.example.org/par"
02                                          # u8 2 arguments
0464617465                                  # u8 4, "date" (before "tenor" by UTF-8 bytes)
04504e0000                                  # 0x04, i32le 20048: days from 1970-01-01 to 2024-11-21
0574656e6f72                                # u8 5, "tenor"
030300313059                                # 0x03, u16le 3, "10Y"
01af010000000000000000000000000000fe        # the value 4.31 = 431 x 10^-2: form 1, e = -2
```

leaf `f2c84a6a656c8baa4761a811b9f81694e64fc4289df0c9e1cd534d84e8991a6a`

`leaf/cell-integer-year-month`: `local.invalid/flow(n: 7, y: 2026, m: 2026-12) = -3`, of type integer

```hand leaf/cell-integer-year-month
00                                    # first byte: a result cell
1200                                  # u16le 18
6c6f63616c2e696e76616c69642f666c6f77  # "local.invalid/flow"
03                                    # u8 3 arguments
016d                                  # u8 1, "m"
0cea070c                              # 0x0c month: u16le 2026, u8 12
016e                                  # u8 1, "n"
090700000000000000                    # 0x09 integer: i64le 7
0179                                  # u8 1, "y"
0bea07                                # 0x0b year: u16le 2026
09fdffffffffffffff                    # the value, the integer -3: 0x09, i64le -3
```

leaf `3679b7633ae7fa3ba0ec9fa68f10b9137e0c2d9ddb4d860dd63e83426e10b81d`

`leaf/input`: the receipt of `local.invalid/face(pos: 1) = 1000000`, signed by the test key of `data.example.org`

```hand leaf/input
03                                                                # first byte: an input leaf
5c1cdcc5627ba64ea5deaef553f37c1a07f1dde8d3362b54632475bbfdb69c1b  # the publisher's receipt hash, 32 raw bytes (vector leaf/input)
```

leaf `78ebb433e77f37d85c28b55d98c44f718fb36faed147aa3a47fc3fedefe5f6a8`

`leaf/dictionary`: code 2 of a two-number key `(1, 3)`

```hand leaf/dictionary
04                  # first byte: a dictionary entry
02000000            # u32le code 2
02                  # u8 2 key positions
080100000000000000  # 0x08, i64le 1
080300000000000000  # 0x08, i64le 3
```

leaf `c2459a44c19c5a80efdc339def3f17e1ad44cdcb347d9c5cfdebde50d8d7f866`

`node/sum`: the sum node over `local.invalid/s(i: 0) = 0` and `local.invalid/s(i: 1) = -791.9`

```hand node/sum
02                                                                # first byte: a sum node
f15acfb0fc5f0c340bb4badf495f91de29b9a1892fb26daefe40aca1b53553e6  # h of the left child: the leaf of local.invalid/s(i: 0) = 0
080000000000000000                                                # S_l = 0: 0x08, i64le 0
080000000000000000                                                # A_l = 0
d0eeecf1b14d6b74bc4908599033689d8e6d39c8db268168fb135435968168f3  # h of the right child: the leaf of local.invalid/s(i: 1) = -791.9
0111e1ffffffffffffffffffffffffffffff                              # S_r = -791.9 = -7919 x 10^-1: form 1, e = -1
01ef1e0000000000000000000000000000ff                              # A_r = 791.9
```

h `2f5a2f6177caa9786ca464c4e36aeec1f906ff55421b09f315bb7a929875b9d7`, S = −791.9, A = 791.9

## 12. Test vectors

`vectors/vectors.json` holds 253 vectors, each `{"id", "description", "input", "expect"}`, and `"probe"` when it was made for a probe of the draft 4 review. A must-fail vector has `"expect": {"verified": false, "code": …}`, and `"cause"` when the code is `E_ROOT_INPUT` for an input's receipt that fails SPEC 10.1 (E7). There are 161 of them, and every one has its code. A must-pass vector whose check is a refusal or none has `"expect": {"verified": true}` (15 of them; four also carry `claim`, 9.6). The audit draws expect their indices (and `tries` for a draw by cell); at `A_f = 0`, `{"by": "cell", "indices", "tries"}` (E12); for `n ≥ size_f`, `{"draw": false, "check_every_cell": true}` (E14).

| ids | count | of which must fail | what they cover |
|---|---|---|---|
| `value/*` | 82 | 42 | 39 typed values with their one encoding, `integer-vs-number`, 41 must-fail spellings and limits, and a JSON number as an integer (3, E18) |
| `leaf/*` | 8 | 1 | cell leaves (number, string and date, integer, year and month, no arguments, a wide value), the input leaf, a dictionary entry; `bad-argument-spelling` |
| `node/sum` | 1 | 0 | the hand-written sum node |
| `tree/plain/1`–`9` | 9 | 0 | MTH with proofs |
| `tree/sum/*` | 14 | 2 | sum trees with proofs; S = 10¹²⁸; exact 34-digit sums; a sum of exactly 300 characters; `bad-A-below-S`, `bad-combine-past-300` (E9) |
| `tree/bad-empty` | 1 | 1 | no tree is empty |
| `result/example`, `result/no-inputs`, `result/key-set-claim` | 3 | 0 | two results, each with its job, manifest, dictionaries, signed root object, key documents and a receipt for every cell (57 and 11), checked also by 9.7 |
| `result/bad-*` | 63 | 63 | 9.1's must-fail receipts, the `all_rows_traced` member's form (5.4, 4.3), input faults with their cause (E7); the ranges, widths and steps of 5.1 and the product of 5.3 (E18, E19); the dictionaries of 5.2 and 5.6; the forms of 5.7, `S` too long or `-0` (E9, E16); the job (8.3) |
| `manifest/bad-*` | 14 | 14 | the five objects of 5.7 alone: extra and missing members, the job's names and order, the parts limit, a dictionary's arity and byte cap; a select on a function with no arguments (E15) |
| `object/*` | 32 | 29 | the members and forms of 8, counts below 2⁶⁴, the key and its document, the signed bytes, time and time order (8.1, 8.2), the root, the job, one host and one job (8.3), the licence and whose declarations (8.4), the cells count, an entry's `sum` and the outputs' reads (9.7); `object/beacon`, `object/two-hosts-one-job` and `object/licence-declared-by-namespace-host` must pass |
| `audit/*` | 26 | 9 | the full key set option, off and on, with and without the claim, a first party's claim, a dictionary complete and incomplete, and a committed key not stored (9.6, 4.3, 4.3.1, 4.3.2); the three draws from a nonce, with `tries`, all-zero and zeros-between value draws, and `n = size_f` (E12–E14); the sums check, `-0` in a top leaf (E16); the size column's checks, the inputs and dictionaries of 9.6, and the bound |

**The vectors are deterministic.** Two generations give the same `vectors.json`, SHA-256 `b9b1c351…70e9`, and `hand.json`, `9b09d757…3f96` as in draft 4 (see `gen.log`). `verify_vectors.py` runs one check per vector (253), six for the hand-written blocks of 11, and one that all six were found: 260 in all, and all pass (`verify.log`). It refuses every malformed input with a code: a check that raises anything else counts as failed.

**What the generator tests itself.** A function missing a cell cannot be built (5.3). A verifier cannot see a missing cell, so draft 4's `result/bad-not-dense` is now this test, printed in `gen.log`.

**New in 4.3.2:** `audit/key-set-dictionary-complete`. **Changed in 4.3.2:** `audit/key-set-dictionary-option-on` is refused again (`E_ROOT_DICT`, as in 4.3), renamed `audit/bad-key-set-dictionary-incomplete`. Every other vector changed only by the version string and what it changes.

**New in 4.3.1:** `audit/bad-key-set-not-stored` and `audit/key-set-claim-first-party-false`. **Changed in 4.3.1:** `audit/bad-key-set-option-on` (expected `E_ROOT_DICT`) is now `audit/key-set-dictionary-option-on` and passes, by the ruling on dictionary groups (9.6). Every vector that carries the claim changed by the member's name; every other changed only by the version string and what it changes.

**New in 4.3:** the 11 vectors of 5.4 and 9.6 named there. No 4.2 vector changed its expected code or description; 97 changed only by the version string and what it changes (`sig`, object ids, and draws seeded by an object id).

**Changed in 4.2:** `result/bad-input-receipt-tampered` expects `E_ROOT_INPUT` with cause `E_SIGNATURE` (was `E_SIGNATURE`, E7); `result/bad-step-json-number` expects `E_CANON_TYPE` (was `E_ROOT_MANIFEST`, E18); `audit/draw-by-cell`'s `tries` is now checked (E14). **Not in 4.2:** the four time-token vectors of 8.5 (E8, E10), which come in a later draft.

**Renamed or replaced since draft 4:** `result/draft4` is `result/example` (now with 57 cells). `result/bad-dictionary-too-large` (4,097 entries supplied) is `result/bad-dictionary-wrong-count`, since 4,097 is now within D. `result/bad-dictionary-refused` and `result/bad-sum-type` are now signed results that go through the verifier (N11). The value vector for 2¹²⁷ shared an id with 2¹²⁷ − 1 in draft 4; it is now `value/number/170141183460..39/2`.

## 13. Codes

| code | from | meaning here |
|---|---|---|
| `E_CANON_NUMBER`, `E_CANON_LIMIT`, `E_CANON_STRING`, `E_CANON_DATE`, `E_CANON_INSTANT`, `E_CANON_BLOB`, `E_CANON_TYPE` | SPEC 3, 4.5 (`canon.check_scalar`) | a value, argument, range bound, step, dictionary entry or read's value not in its lexical form, or past its limit; `E_CANON_TYPE` for any of them of the wrong JSON kind (3, E18) |
| `E_CANON_INTEGER`, `E_CANON_YEAR`, `E_CANON_MONTH` | SPEC 3.9, spec-0.7.3 | the same, for the three newer types |
| `E_CANON_ARG_NAME`, `E_CANON_NAME` | SPEC (`canon.check_arg_name`, `check_function_name`) | an argument name or function name in the manifest or the job |
| `E_SCHEMA` | SPEC | the root object's members and forms (8), its counts below 2⁶⁴ included (E19) |
| `E_TIME_ORDER` | SPEC | the root object's `asof` after its `issued` (8); an input's receipt issued after the result (9.1 step 7, M5) |
| `E_KEY_UNAVAILABLE`, `E_KEY_DOC` | SPEC 9.3, 9.2 | no key document for the host of `computed_by`, or one that fails SPEC 9.2 (8.2 step 2, E11); for an input's publisher, a cause under `E_ROOT_INPUT`; the namespace host's document missing when the licence is recomputed (8.4, E6) |
| `E_KEY_UNKNOWN`, `E_KEY_NOT_VALID`, `E_SIGNATURE` | SPEC 9.5, 10.1 | the key, its window at `issued`, the signature of the root object; for an input's receipt, a cause under `E_ROOT_INPUT` (E7) |
| `E_ROOT_TIME` | this document | a key with `valid_to` and no passing time token; until token vectors exist, every object whose key has `valid_to`, however far off (8.2, E10) |
| `E_ROOT_MANIFEST` | this document | the job's or an entry's form (5.7), `all_rows_traced` included (5.4, 4.3), a stated `sum` or `abs_sum` too long or `-0` (E9, E16), a count, width or product of widths at or past 2⁶⁴ (E19), the job hash, the job against the object or the entry, the entry's index or manifest path, a range, a size, a sum type, a size column, an empty tree, the whole manifest's counts (9.7) |
| `E_ROOT_PLACE` | this document | a key with no place: wrong arguments, off a range, not in a dictionary, or a stated index or part that is not the computed one |
| `E_ROOT_DICT` | this document | a dictionary past either cap, of the wrong size or arity, not strictly sorted, not the committed one, or not its source's key set; with the full key set option on, an input that is not the publisher's whole stored key set where it claims to be (other than a first party's), or, without the claim, not exactly the publisher's stored keys within its regular groups' ranges: a stored key left out (a dictionary does not narrow the set) or a key not stored (9.6, 4.3, 4.3.2) |
| `E_ROOT_PATH` | this document | a receipt not of its form, a path node's or top leaf's `S` or `A` too long or `-0` (E9, E16), a part path or top path that does not reach its root, or an input whose receipt is missing, a withdrawal, or not this cell |
| `E_ROOT_SUM` | this document | `A < |S|` at a combine, a computed sum past 300 characters (so past `i16le`, E9), or a function's parts that do not total its entry's `sum` and `abs_sum` |
| `E_ROOT_INPUT` | this document, new in 4.1 | an input's receipt of another function or version than the entry's (M1); an input's receipt after the result's `asof`; an input's receipt that fails SPEC 10.1 through step 6, reported with SPEC's code as its cause (E7); or a stored function the calculation reads that is not an input of the job. The `asof` relation is SPEC 10.1 step 7.5's, which SPEC reports as `E_TIME_ORDER`: it is kept under a root code on purpose, with the other input faults, and a verifier that shares code with SPEC's receipt verifier must not report it as `E_TIME_ORDER` (M8). |
| `E_ROOT_JOB` | this document | two root objects from one host with one job and a different `root` or `manifest_root` |
| `E_ROOT_LICENCE` | this document | SPEC 8.5 gives no licence, so no root object is formed; or the recomputed licence, with the namespace host's declarations, is not the object's (8.4, E6) |

## 14. The reviews' findings, and how each is closed

"Structure" means the case can no longer be written. "Check" means a verifier step refuses it, with a code and vectors. "Text" means the rule is stated where a verifier of one cell cannot check it, with the auditor's step and its vectors.

### 14.0000 The claim's name and three rulings (4.3.1), the third withdrawn (4.3.2)

The owner chose the name on 13 Dec 2026 (instruction 2026-12-13-21); the planner's three rulings answer the Rust verifier's questions on 4.3 (instruction 2026-12-13-19).

| point | where | vectors |
|---|---|---|
| the member is `all_rows_traced`, final; in words, every row the publisher had as of `asof` is traced | 1, 5.4, 5.7, 9.6, 13 | every vector of 14.000 that carries it, by its new name |
| a claim on a first party input, with the option on, is reported as `first party` and never tested, true or false | 9.6 | `audit/key-set-claim-first-party`, `audit/key-set-claim-first-party-false` |
| `false` is refused at the form check whatever the option | 5.4 | `result/bad-key-set-claim-false-member` |
| with the option on and no claim, a dictionary group is unrestricted (**withdrawn in 4.3.2**: it does not narrow the set, as in 4.3) | 9.6, 13 | `audit/bad-key-set-dictionary-incomplete` (4.3's `audit/bad-key-set-option-on`; it passed in 4.3.1 as `audit/key-set-dictionary-option-on`), `audit/key-set-dictionary-complete`, `audit/key-set-selection-by-range`, `audit/bad-key-set-not-stored` |

### 14.000 The owner's ruling on M4 (4.3)

The owner ruled on 13 Dec 2026, through the planner (instructions 2026-12-13-15 and -16): the declared selection by default; the full check only when whoever checks asks for it; the count stated; and an optional signed statement for each input.

| point | where | vectors |
|---|---|---|
| an input's key set is the first party's declared selection; "within the declared key space" is all that is claimed; a self-named input dictionary is legal and unchecked | 1, 9.6 | `audit/key-set-option-off` |
| the full key set option belongs to the audit; with it on, every input against the publisher's whole stored key set from the mesh, as 4.2 | 9.6 | `audit/bad-key-set-option-on` (in 4.3; since 4.3.2 `audit/bad-key-set-dictionary-incomplete`), `audit/key-set-selection-by-range` |
| the count of each input's committed cells is fixed by the signed object | 9.6 (5.3, 5.4, 8, 9.7) | none new: `result/bad-entry-size`, `object/bad-cells` |
| deeper levels are fixed by each input's own receipt, and not walked or counted | 9.6 | text only |
| the optional claim (`whole_key_set` in 4.3, `all_rows_traced` since 4.3.1): its form, tested only with the option on, proves nothing for a first party input | 5.4, 5.7, 9.6, 13 | `result/key-set-claim`, `result/bad-key-set-claim-string`, `result/bad-key-set-claim-false-member`, `result/bad-key-set-claim-on-computed`, `audit/key-set-claim`, `audit/bad-key-set-claim-false`, `audit/key-set-claim-option-off`, `audit/key-set-claim-first-party` |

### 14.00 Errata of 4.1.1 (4.2)

Each erratum's proposed wording is in the text at the place it names, adapted only to fit.

| erratum | what changed | where | vectors |
|---|---|---|---|
| E1 | an empty `select` reads the whole function | 5.5, 5.7, 9.7 | none (no listed vector) |
| E2 | the licence's function name is the job's last function | 8.4 | `object/licence-declared-by-namespace-host` |
| E3 | a key list the first party publishes itself is its declared selection | 1, 9.6 | none |
| E4 | only the cells the calculation holds are committed; "Four properties follow" | 1 | none |
| E5 | the count at the top | Files | text only |
| E6 | declarations from the key document of the host of the last function's namespace | 8.4, 13 | `object/licence-declared-by-namespace-host`, `object/bad-licence-declared-by-first-party-only` |
| E7 | an input's receipt that fails SPEC 10.1: `E_ROOT_INPUT` with SPEC's code as `cause` | 9.1 step 7 and its table, 13, 12 | `result/bad-input-receipt-tampered` (changed), `result/bad-input-key-document-missing`, `result/bad-input-receipt-time-order` |
| E8 | `sig` is of `payload`; a token stamps the id's 32 bytes | 8 (`sig`), 8.1, 8.2 steps 4–5, 8.5 | `object/bad-signed-id-hex` (the token vectors: later) |
| E9 | a sum is at most 300 characters; stated: its structure's code; computed: `E_ROOT_SUM` | 3.1, 5.7, 6.2, 9.3 step 0, 13 | `object/bad-sum-too-long`, `result/bad-path-S-too-long`, `tree/sum/300-characters`, `tree/sum/bad-combine-past-300` |
| E10 | the interim time rule covers a far-off `valid_to` | 8.2 step 5, 8.5, 13 | `object/bad-revoked-far-future` (the four token vectors: later) |
| E11 | a missing key document is `E_KEY_UNAVAILABLE`, a malformed one `E_KEY_DOC` | 8.2 step 2, 9.1 step 0, 13 | `object/bad-key-document-missing` |
| E12 | no value draw at `A_f = 0`: a draw by cell instead | 9.3, 9.4 step 1 | `audit/draw-by-value-all-zero` |
| E13 | the draw by value defined by its result; the walk reaches it | 9.3 | `audit/draw-by-value-zeros-between` |
| E14 | `tries` defined and checked; `n ≥ size_f` is not a draw | 9.2 | `audit/draw-by-cell` (changed), `audit/draw-by-cell-n-equals-size` |
| E15 | a non-empty `select` on a function with no arguments is `E_ROOT_MANIFEST` | 5.5, 9.7 | `manifest/bad-select-on-no-arguments` |
| E16 | `S` and `A` never `-0`, wherever received | 6.2, 5.7, 13 | `result/bad-path-minus-zero`, `audit/bad-sums-minus-zero` |
| E17 | a size column names an input of the job (already in the text) | 5.7 (vector named) | `result/bad-size-column-computed` |
| E18 | the JSON kind first, `E_CANON_TYPE`, for all nine types and for `lo`, `hi`, `step` and reads | 3, 5.1, 5.7, 13 | `result/bad-step-json-number` (changed), `value/bad-integer-json-number`, `result/bad-range-lo-json-number` |
| E19 | every count below 2⁶⁴; a range's width and the product of widths too | 5.1, 5.3, 5.7, 8, 13 | `result/bad-range-too-wide`, `result/bad-size-product-overflow`, `object/bad-cells-2-64` |

### 14.0 The review of 4.1: findings M1–M9 (4.1.1)

| # | finding | closed by | how | vectors |
|---|---|---|---|---|
| M1 (blocking) | an input receipt's `fn_hash` never compared with the entry's | **check** | 9.1 step 7: `ns/fn` and `fn_hash` are the entry's, `E_ROOT_INPUT` (the planner's code) | `result/bad-input-other-fn-hash` (probe 21) |
| M2 | a withdrawal as an input receipt crashed the verifier | **check** | 9.1 step 7: not a withdrawal, `E_ROOT_PATH` | `result/bad-input-withdrawn` (probe 22) |
| M3 | outputs' reads not checked | **check** | 5.5 and 9.7: function, keys, value, `lo`/`hi` on a regular range's grid, `E_ROOT_MANIFEST` | `object/bad-output-unknown-function`, `-unknown-key`, `-range-on-dictionary` (probes 33–35) |
| M4 | an input's dictionary naming itself makes 9.6 circular | **text** | (4.1.1; replaced in 4.3 by the owner's ruling, 14.000) the reviewer's lean, ruled by the planner and open to the owner: self-named input dictionaries against the publisher's whole stored key set from the mesh (9.6); otherwise a declared selection (1) | none: an auditor's check against the mesh |
| M5 | input receipt's `issued` not bounded | **check** + **text** | 9.1 step 7: `receipt.issued ≤ result.issued`, `E_TIME_ORDER`; 9.6: keep the original receipts across a key rotation | `result/bad-input-issued-after-result` (probe 20) |
| M6 | no inputs: `inputs_root` left to 9.7 | **check** | 9.1 step 1 | `result/bad-no-inputs-root` (probe 32) |
| M7 | `abs_sum` negative or below `|sum|` | **check** | 5.7 | `manifest/bad-abs-sum-below-sum`, `manifest/bad-abs-sum-negative` |
| M8 | `E_ROOT_INPUT` and SPEC's `E_TIME_ORDER` | **text** | section 13 | none |
| M9 | the cost of a required `from` | **text** | 5.2; U's commitment plan lists R's extra stored key lists | none |

The build session reruns its probes 20, 21, 22, 32, 33, 34 and 35 against 4.1.1; when they end as this text says, 4.1.1 stands (instruction 2026-12-12-06).

### 14.1 The draft 4 review: findings N1–N15

| # | finding | closed by | how | vectors |
|---|---|---|---|---|
| N1 | no `inputs_root` for a result with no inputs | **structure** | SHA-256 of the empty string (6.3); the first party's own licence (8.4) | `result/no-inputs` |
| N2 | the parts' sums never checked | **check** | 6.3 and 9.3 step 0: every part's `S`, `A` against the entry, before any value or size draw, `E_ROOT_SUM` | `audit/sums`, `audit/bad-sums` |
| N3 | no exact grammar for the manifest's objects | **check** | 5.7's table for entry, group, descriptor, output and job; canonical string steps, whole for integer, date, year and month (5.1); one key per range; keys equal types; `check_arg_name`; `0 ≤ part_bits ≤ 32`; parts < 2³² | `result/bad-step-*`, `bad-integer-step-half`, `bad-step-json-number`, `bad-base-plus-zero`, `bad-regular-two-keys`, `bad-dictionary-keys-types`, `bad-argument-name`, `result/bad-range-6`, `manifest/bad-*`, `object/bad-part-bits` |
| N4 | the job not tied to the object or entries | **check** | 9.1 steps 1 and 2: `asof`, `arithmetic`, `inputs_root`; `fn_hash`, `role`; distinct names (8.3) | `result/bad-job-asof`, `bad-job-inputs-root`, `bad-job-fn-hash`, `bad-job-role`, `manifest/bad-job-duplicate-name` |
| N5 | `E_ROOT_JOB` misses a change of manifest | **check** | per host, over `root` or `manifest_root` (8.3); two hosts are not a fault | `object/bad-two-manifests-one-job`, `object/two-hosts-one-job` |
| N6 | input receipt not checked against `asof`; self-declared role | **check** + **text** | 9.1 step 7, `E_ROOT_INPUT`; 9.6: every stored function read is an input, which a reader of one cell cannot see | `result/bad-input-after-asof`, `audit/inputs-declared`, `audit/bad-stored-as-computed` |
| N7 | time token only stated | **text** + **check** | exact form; the acceptance rule of Part D point 2 (8.2 step 5); the interim rule refuses every object whose key has `valid_to`. Token vectors come in a later draft. | `object/bad-time-members`, `bad-time-not-list`, `bad-revoked-no-token`, `bad-revoked-garbage-token` |
| N8 | `beacon`, `sig`, time order, `cells` | **check** | `beacon` exact; `sig` 128 lower-case hex; `asof ≤ issued`, `E_TIME_ORDER`; `cells` checked by 9.7 | `object/beacon`, `bad-beacon-number`, `bad-sig-upper-case`, `bad-issued-before-asof`, `bad-cells` |
| N9 | the size draw's conditions; the script assumed `K` last | **check** | 9.4 step 0, `E_ROOT_MANIFEST`; the index by 5.3 from `size_keys`; `K` is first in the vector | `audit/draw-by-size`, `audit/bad-size-keys`, `audit/bad-size-column-plain`, `result/bad-size-column-unknown`, `result/bad-size-keys-unknown` |
| N10 | the first party chooses the key space | **text** + **check** | 1 says the commitment covers the declared key space; the descriptor's `from` (5.2), checked by a reader to be an input, and by the 9.6 auditor to be the whole key set | `result/bad-from-not-input`, `manifest/bad-dictionary-member`, `audit/dictionary-from`, `audit/bad-dictionary-incomplete` |
| N11 | three vacuous must-fail vectors; no probe vectors | **check** | `bad-sum-type` and `bad-dictionary-refused` are signed results through the verifier; `bad-not-dense` is the generator's test (12); a vector for every probe (below) | `result/bad-sum-type`, `result/bad-dictionary-refused` |
| N12 | the receipt's `part` never read | **check** | 9.1 step 6, `E_ROOT_PLACE` | `result/bad-wrong-part` |
| N13 | crashes instead of refusals | **check** | 5.2's order (lexical before ordering); a missing receipt is `E_ROOT_PATH`; `NaN` fails the number check; the verifier counts any other exception as a failure | `result/bad-dictionary-not-number`, `bad-input-receipt-missing`, `bad-step-nan` |
| N14 | `reads` undefined; "needs an outside service"; blob order | **text** | `reads` is a JSON selector (5.5); `openssl ts` offline (8.5); the blob order is stated as arbitrary (5.2) | `manifest/bad-output-reads-text`, `manifest/bad-output-member` |
| N15 | no byte cap on a dictionary | **check** | 65,536 entries and 1 MiB of JCS, measured as 5.6 says (the owner's ruling) | `result/bad-dictionary-refused`, `manifest/bad-dictionary-bytes` |

**The probes that draft 4 handled wrongly.** Each now ends with the wanted outcome, by the vector named. Every one of these vectors carries `"probe"`.

| probe | draft 4 | wanted | vector | code now |
|---|---|---|---|---|
| A6 | accepted | refused | `result/bad-wrong-part` | `E_ROOT_PLACE` |
| A10 | accepted | refused | `result/bad-base-plus-zero` | `E_ROOT_MANIFEST` |
| B3 | ok at 4,097 | refused past the new D | `result/bad-dictionary-refused` (65,537) | `E_ROOT_DICT` |
| B4 | crash | refused | `result/bad-dictionary-not-number` | `E_CANON_NUMBER` |
| B5 | `E_ROOT_PLACE` | `E_ROOT_MANIFEST` | `result/bad-dictionary-keys-types` | `E_ROOT_MANIFEST` |
| B6 | accepted | refused | `result/bad-regular-two-keys` | `E_ROOT_MANIFEST` |
| C1 | accepted (text silent) | refused by the 9.6 auditor | `audit/bad-stored-as-computed` | `E_ROOT_INPUT` |
| C3 | crash | refused | `result/bad-input-receipt-missing` | `E_ROOT_PATH` |
| C5 | accepted (text silent) | refused | `result/bad-input-after-asof` | `E_ROOT_INPUT` |
| D4 | accepted | refused | `object/bad-revoked-garbage-token` | `E_ROOT_TIME` |
| D5 | accepted | refused | `object/bad-time-members`, `object/bad-time-not-list` | `E_SCHEMA` |
| D6 | accepted | refused | `object/bad-beacon-number` (and `object/beacon` passes) | `E_SCHEMA` |
| D7 | accepted | refused | `object/bad-sig-upper-case` | `E_SCHEMA` |
| D9 | accepted (text silent) | refused | `object/bad-issued-before-asof` | `E_TIME_ORDER` |
| D10 | accepted | refused | `result/bad-job-asof` | `E_ROOT_MANIFEST` |
| D11 | accepted | refused | `result/bad-job-inputs-root` | `E_ROOT_MANIFEST` |
| D12 | accepted | refused | `result/bad-job-fn-hash`, `result/bad-job-role` | `E_ROOT_MANIFEST` |
| D13 | accepted (text silent) | refused by a reader of the whole manifest | `object/bad-cells` | `E_ROOT_MANIFEST` |
| D14 | generator stops | defined | `result/no-inputs` | passes |
| D16 | accepted | refused | `object/bad-two-manifests-one-job` | `E_ROOT_JOB` |
| E5, E6, E7 | accepted | refused | `result/bad-step-1-0`, `bad-step-1_0`, `bad-step-infinity` | `E_CANON_NUMBER` |
| E8 | crash | refused | `result/bad-step-nan` | `E_CANON_NUMBER` |
| E9 | accepted | refused | `result/bad-integer-step-half` | `E_ROOT_MANIFEST` |
| E10 | accepted | refused | `result/bad-range-6` | `E_ROOT_MANIFEST` |
| E12 | accepted | refused | `result/bad-step-json-number` | `E_ROOT_MANIFEST` |
| E16 | accepted | refused | `result/bad-argument-name` | `E_CANON_ARG_NAME` |
| F1 | accepted | refused by the auditor | `audit/bad-sums` | `E_ROOT_SUM` |
| F2 | accepted | refused | `result/bad-size-column-unknown`, `audit/bad-size-keys` | `E_ROOT_MANIFEST` |
| F3 | accepted | refused | `audit/bad-size-column-plain`, `result/bad-size-keys-unknown` | `E_ROOT_MANIFEST` |
| F4 | script assumed `K` last | reads `size_keys` | `audit/draw-by-size` (`K` first) | passes |

That is the 25 wrongly accepted, the 3 crashes (B4, C3, E8) and the 3 handled wrongly otherwise (B5, D14, F4), plus B3 at the new D. The probes draft 4 already handled are unchanged; D3, D8 and D15 also name their vectors (`object/bad-revoked-no-token`, `object/bad-key-window`, `object/bad-two-roots-one-job`).

**Not changed, by the review's advice:** sections 3, 4 and 6's bytes, and so section 11 and `hand.json`.

### 14.2 The draft 3 review (draft 4's table, kept)

| # | finding | closed by | how |
|---|---|---|---|
| 1 | irregular keys prove two values for one key | **structure** | every function is dense with a computed index (5.3). A dictionary is strictly sorted, which is checked (`E_ROOT_DICT`). Neighbours, `first` and `last` are gone (ruling 1). |
| 2 | lexical forms unchecked | **check** | step 5 of 9.1 (step 4 in 4.1), `E_CANON_*`; 41 `value/bad-*` vectors and `leaf/bad-argument-spelling` |
| 3 | two signed objects | **structure** | one object with exact members, the id without `sig` and `time`, `beacon` inside (8); `E_SCHEMA` vectors and a real signature in `result/draft4` (now `result/example`) |
| 4 | publish-batch leaf binds values | **structure** | the batch kind left the document (ruling 7). Input leaves bind receipt hashes under `0x03` (ruling 2, 4). |
| 5 | seed grinding | **structure** | the seed is the auditor's nonce, taken after the object is held, and draws bind the id (9.2). `job` with `E_ROOT_JOB`. No bound for other seeds (ruling 3). |
| 6 | error codes | **check** | SPEC's `E_CANON_*`, eight named `E_ROOT_*` codes (13), and a code on every must-fail vector. `E_RR_RESERVED` is dropped: nothing parses binary. |
| 7 | year 0000 | **check** | `E_CANON_YEAR` (`value/bad-30`), and `0000-01` is refused with `E_CANON_MONTH` |
| 8 | licence contradicts 8.5 | **check** | `canon.inherit_licence`, refusals included; `E_ROOT_LICENCE` (ruling 4) |
| 9 | JSON numbers, null, `as_of` | **check** | counts as strings, no `null`, `asof`; `E_SCHEMA` vectors |
| 10 | 9.1 does not verify the object | **check** | step 0 by 8.2; imprint is the 32 raw bytes; the verifier compares `root`, `manifest_root` and `job` |
| 11 | key order and range checks | **check** | the order of every type (5.2); ranges over number, integer, date, year and month (5.1); one type per key position, checked; `result/bad-range-*`, `bad-off-range`, `bad-between-steps`, `bad-argument-type` |
| 12 | size draw with irregular keys; hard-coded column | **structure** + **check** | candidates are computed from the dense entry (9.4). The verifier reads `size_column` and `size_keys`, and the size column is not the first group. |
| 13 | leaf grammars share first bytes | **structure** | one grammar per first byte (3.2) |
| 14 | empty columns | **check** | no empty tree; `E_ROOT_MANIFEST` (`tree/bad-empty`, `result/bad-not-dense`) |
| 15 | key rotation and revocation | **check** | window at `issued`; a token from before `valid_to` (ruling 6); `object/bad-key-window`, `object/bad-revoked-no-token` |
| 16 | write-log leaf | **structure** | left the document (ruling 7); `0x07`+ is reserved for it |
| 17 | binary64 | **structure** + **check** | only `decimal34` is committed (ruling 8); `object/bad-binary64` |
| 18 | verifier checks the generator against itself; must-fail vectors missing | **check** | an independent verifier; the hand-written bytes of 11; 82 must-fail vectors. The listed cases are covered where they still exist; neighbours, ranges' overlap and references no longer exist. |
| 19 | nits | **structure** | −2¹²⁷ is stated in the table; `0x08` is "number with an i64 value"; "a cell named by an output" (9.2); the revision is cited; leaves bind names, not `fn_hash` (4) |

**Not yet done:**
- **The Rust verification** of these vectors, written from this text (the review's Part D point 3). It may start on sections 3, 4 and 6 now and on the rest with 4.1.
- **Token vectors** for 8.2 step 5. Until they exist, the interim rule applies.
- **The owner's ruling** on whether the verifier and audit command are open source is still pending.
