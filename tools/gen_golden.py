"""Derive datumesh-cli run-vectors' expected output, one line per vector file under DIR (sorted
by path components, as the Rust test sorts), from the files alone: id, error, and the kind's
output members the vector gives. A valid mesh vector without bindings and endpoints (spec
0dac072, DEFECTS.md RS-38) has them derived from the mesh document in its env, unknown
endpoints dropped; since 3f79313 the vectors carry them. Since spec-0.4.3: keys vectors
with declarations carry them as an output; the kinds licence and entitlement. Since spec-0.5.0 the kinds
class (flattened, class_hash), normalisation (no output), key (decoded; given class_hash also object, object_id and class_hash echoed), describe (no output) and
define (canonical, sha256) are run. Since spec-0.6.0 the mesh endpoint whatif is known; scenario envelopes and the
function describe answer add no output member (outcome only; describe none). Since the classes round the kind
find-result (a search result: publisher, source and facets are checked) is run and has no output member. Since
spec-0.7.1 the files-host kinds (files, files-bindings, files-versions, files-members, catalog, asof-pick) and key-not-held
are skipped like the formula evaluator kinds; so is the class layer's kind subclass. Usage: python3 tools/gen_golden.py spec/vectors"""
import json, os, sys
OUT = {"jcs": ["canonical", "sha256"], "scalar": ["canonical", "sha256"], "cell": ["canonical", "sha256"],
       "ref": ["canonical", "sha256"], "function": ["canonical", "sha256"],
       "uri": ["object", "canonical", "sha256", "https"], "keyid": ["key_id"], "keys": ["key_ids", "declarations"],
       "receipt": ["canonical", "sha256", "sig", "level", "blob_checked", "code"], "unit": ["unit"],
       "envelope": ["outcome", "trust", "receipt_hash", "results"],
       "batch": ["results", "outcome"], "whatif-cells": ["results", "outcome"],
       "slice": ["canonical", "sha256", "slice_id", "members_hash", "entry"],
       "mesh": ["bindings", "endpoints", "whatif_rule"],
       "licence": ["licence", "reason"], "entitlement": ["entitled", "reason"],
       "class": ["flattened", "class_hash"], "normalisation": [], "key": ["decoded", "object", "object_id", "class_hash"], "describe": [], "find-result": [],
       "define": ["canonical", "sha256"]}
KNOWN = {"blob", "cell", "cells", "descriptor", "explain", "find", "jobs", "manifest", "receipt", "slice", "verify",
         "versions", "describe", "whatif"}
SKIP = {"checks", "formula", "formula-eval", "excel", "decimal", "call",
        # spec-0.7.1: the kinds of a host of plain files are checked by tools/files.py, not by verifier libraries (a
        # verifier verifies given receipts and resolves no names; CONTRACT-spec-0.7.1 S7, F2.6), and key-not-held is the
        # body of the reference mesh's convenience routes, carried by no protocol envelope (S8, 5.6): skipped
        "files", "files-bindings", "files-versions", "files-members", "catalog", "asof-pick", "key-not-held",
        # the class layer (provisional): what defining a subclass makes (16.3) is run by the formula library, not by a
        # verifier library: skipped like the formula evaluator kinds
        "subclass"}
root = sys.argv[1]
files = []
for d, _, fs in os.walk(root):
    files += [os.path.join(d, f) for f in fs if f.endswith(".json")]
for f in sorted(files, key=lambda p: [os.fsencode(c) for c in p.split(os.sep)]):
    v = json.load(open(f, encoding="utf-8"))
    k = v["kind"]
    if k in SKIP:
        o = {"id": v["id"], "error": None, "skipped": k}
    elif v["valid"]:
        o = {"id": v["id"], "error": None}
        for m in OUT[k]:
            if m in v:
                o[m] = v[m]
        if k == "mesh" and "bindings" not in v:
            d = json.loads(v["env"]["mesh"]["https"]["body"])
            o["bindings"] = d["bindings"]
            o["endpoints"] = {n: u for n, u in d["endpoints"].items() if n in KNOWN}
    else:
        o = {"id": v["id"], "error": v["error"]}
    line = json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    print(line.replace("\u2028", "\\u2028").replace("\u2029", "\\u2029"))
