//! `datumesh-cli run-vectors` output is byte for byte the expected output for every vector.
//!
//! `run-vectors-0.2.1.jsonl` was captured from the 0.2.1 binary, fed every file under
//! `spec/vectors` at spec-0.2.1 (sorted by path) as one compact JSON line each. For
//! spec-0.3.0, `run-vectors-0.3.0.jsonl` was derived from the vector files' expected results
//! alone (`id`, `error`, and the kind's output members the vector gives, `code` included, as
//! one JCS line); the same derivation reproduces `run-vectors-0.2.1.jsonl` byte for byte from
//! the spec-0.2.1 vectors. The lines of the 339 old vectors are unchanged except
//! `invalid/envelope-wrong-asof`, whose expected result spec-0.3.0 changed. For spec-0.4.0
//! and spec-0.4.1 the files are derived by `tools/gen_golden.py`: a vector of a kind for
//! formula evaluators (`formula`, `formula-eval`, `excel`, `decimal`) gives
//! `{"error":null,"id":…,"skipped":<kind>}`, and a valid `mesh` vector's `bindings` and
//! `endpoints` are derived from its mesh document, unknown endpoints dropped (the vectors do
//! not carry them, DEFECTS.md RS-38); since spec-0.4.3 a valid `keys` vector carries `declarations`
//! when its document has them, and the kinds `licence` (`licence`, `reason`) and `entitlement`
//! (`entitled`, `reason`) are run. Each revision's file keeps the previous one's lines
//! unchanged; `run-vectors-0.5.0.jsonl` adds the kinds `class`, `normalisation`, `key`, `describe` and
//! `define` (and a skipped line for each new `call` vector). `run-vectors-0.6.1.jsonl` (spec-0.6.1,
//! 42979b5) is derived by `tools/gen_golden.py` from the 1711 vector files; its lines of the 1569
//! older vectors are the lines of `run-vectors-0.6.0.jsonl`, and the 20 `formula` and `formula-eval`
//! vectors are skipped. `run-vectors-0.6.2.jsonl` (spec-0.6.2, 39d6849) is derived the same way from the
//! 1870 vector files; its lines of the 1711 older vectors are those of `run-vectors-0.6.1.jsonl`, and the 35
//! new `formula` and `formula-eval` vectors are skipped. `run-vectors-classes-round.jsonl` (the classes round,
//! datumesh-spec-cr ba988ea, CONTRACT-classes-round) is derived the same way from the 2060 vector files; its lines of the
//! 1870 older vectors are those of `run-vectors-0.6.2.jsonl` (the two rewritten K5 `formula` vectors are skipped, so
//! their lines are the same), and the 190 new ones are 42 `call` and 19 `formula` (skipped) and 129 run, among them
//! the 16 of the new kind `find-result`, which have no output member. `run-vectors-spec-0.7.0.jsonl` (datumesh-spec-cr
//! 8ca67ea, spec-0.7.0 draft) is derived the same way from the 2134 vector files; its lines of the 2060 older vectors are
//! those of `run-vectors-classes-round.jsonl`, and the 74 new ones add the withdrawal and slice-members vectors (their
//! outputs are the vectors' own, such as the receipt hash and trust of a not_covered envelope with a withdrawal). At datumesh-spec-cr 6d0a5c5 (2138 vector files) the file gains 4 lines, the 2 new `receipt` vectors (step 7.5 as a lower bound) and the 2 new `formula-eval` vectors (skipped); the lines of the other vectors are unchanged. `run-vectors-spec-0.7.1.jsonl` (datumesh-spec branch spec-0.7.1 at 0edfd28, not yet released) is derived the same way from the
//! 2300 vector files; its lines of the 2139 older vectors are those of `run-vectors-spec-0.7.0.jsonl`, in the same order, and of
//! the 161 new ones 43 are run (`envelope`, `describe`, `find-result`, `mesh`) and 118 skipped: the kinds of a host of plain
//! files (`files`, `files-bindings`, `files-versions`, `files-members`, `catalog`, `asof-pick`), checked by the spec's
//! tools/files.py, and `key-not-held`, the body of the reference mesh's convenience routes (`tools/gen_golden.py` skips them). `run-vectors-spec-0.7.3.jsonl` (datumesh-spec branch spec-0.7.3 at b3d2a22, not yet released) is derived the same
//! way from the 2660 vector files; its lines of the 2300 older vectors are those of `run-vectors-spec-0.7.1.jsonl`, in the
//! same order, and of the 360 new ones the 53 `decimal/sample-*` of the X round and the 141 `call`, `formula` and
//! `formula-eval` of the units round are skipped, and the units round's 166 others (`scalar`, `function`, `unit`, `uri`,
//! `slice`, `receipt`) are run. `run-vectors-class-layer.jsonl` (the class layer, datumesh-spec-over 77d2347, provisional until the spec's tag) is derived the same way by `tools/gen_golden.py` from the 2777 vector files; its lines of the 2660 older vectors are those of `run-vectors-spec-0.7.3.jsonl`, byte for byte and in the same order (checked by script, by id), and of the 117 new ones 103 are skipped (20 `formula`, 59 `formula-eval`, 24 `subclass`: what defining a subclass makes is the formula library's) and 14 are run (the 8 `class`, 1 `function`, 3 `receipt` and 2 `describe` vectors of the class layer); the lines of the 2775 vectors of its earlier state (8258c32) are the same. At datumesh-spec-many (the branch what-if-many, not yet released, 2798 vector files) the file gains 21 lines, the vectors of the kind `whatif-cells` (8 valid, 13 invalid: the lists the overrides do not reach, SPEC 5.9), all run; its 2777 older lines are unchanged and in the same order (checked by script). At the word that stops (datumesh-spec-many a71eed1, provisional, 2877 vector files) the file gains 65 lines: 13 run (4 `envelope`, 9 invalid `envelope`) and 52 skipped (`formula`, `formula-eval`); its 2812 older lines are unchanged and in the same order (checked by script, by id). At the rows by value (the spec's branch where at 700c214, provisional, 2958 vector files) the file gains 81 lines: 27 run (3 `slice` and 5 invalid, 2 `receipt` and 2 invalid, 15 `entitlement`) and 54 skipped (`formula`, `formula-eval`); its 2877 older lines are unchanged and in the same order (checked by script). At the checks beside a figure (the spec's branch checks at 665ff23, provisional, 3102 vector files) the file gains 144 lines: 70 run (12 `envelope` and 28 invalid, 8 `class` and 17 invalid, 1 `describe` and 1 invalid, 1 `batch`, 2 `whatif-cells`) and 74 skipped (72 of the new kind `checks`, 2 `subclass`); its 2958 older lines are unchanged and in the same order (checked by script). At the what-if that reaches every list (the spec's branch whatif, provisional, 3158 vector files) the file loses the 10 lines of the vectors of `lists_missed`, which is in no release, and gains 66: 19 run (3 `mesh`, 5 `whatif-cells` and 11 invalid) and 47 skipped (`checks`); its 3092 other lines are unchanged and in the same order (checked by script). The crosscheck harness depends on this interface, so any change to it must be
//! deliberate.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use datumesh_core::json;

#[test]
fn run_vectors_output_is_the_expected_output() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../spec/vectors");
    let mut files = Vec::new();
    datumesh_cli::collect(&dir, &mut files).expect("spec/vectors is readable (git submodule update --init)");
    files.sort();
    let mut input = String::new();
    for f in &files {
        let v = json::parse(&std::fs::read(f).unwrap()).unwrap();
        input.push_str(&datumesh_cli::line(&v));
        input.push('\n');
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_datumesh-cli"))
        .arg("run-vectors")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // Written from another thread: the output is read while the input is still being sent,
    // so neither pipe can fill up and block the other.
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap().unwrap();
    assert!(out.status.success());
    let want =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/run-vectors-class-layer.jsonl")).unwrap();
    let got = String::from_utf8(out.stdout).unwrap();
    let want = String::from_utf8(want).unwrap();
    assert_eq!(got.lines().count(), files.len());
    for (i, (g, w)) in got.lines().zip(want.lines()).enumerate() {
        assert_eq!(g, w, "line {} ({}) differs", i + 1, files[i].display());
    }
    assert_eq!(got, want);
}
