"""Joins cond_out/out_*.txt (by position in the keys of es.tsv) and the pattern rules (cond_rules.py)
into crates/dna-health/data/conditions/it.tsv, in the order of es.tsv.
Usage: python -X utf8 tools/translate/it/merge_conditions.py   (run from this folder)
"""
import glob
import json
import os
import sys

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
import cond_rules  # noqa: E402

root = os.path.normpath(os.path.join(here, "..", "..", ".."))
es = [l.rstrip("\n").split("\t") for l in open(root + "/crates/dna-health/data/conditions/es.tsv", encoding="utf-8") if l.strip()]
keys = [r[0] for r in es]
assert keys == json.load(open(here + "/cond_keys.json", encoding="utf-8"))
tr = {}
for f in sorted(glob.glob(here + "/cond_out/out_*.txt")):
    for ln in open(f, encoding="utf-8", newline="").read().split("\n"):
        ln = ln.rstrip("\r")
        if not ln:
            continue
        i, _, v = ln.partition("\t")
        if int(i) in tr:
            print("dup", i)
        tr[int(i)] = v.replace("­", "").strip()
missing = []
out = []
for i, k in enumerate(keys):
    v = tr.get(i)
    if v is None:
        v = cond_rules.rule_all(k)
    if v is None:
        missing.append((i, k))
        continue
    if not v or "\t" in v or "\n" in v:
        print("BAD", i, repr(v))
    out.append((k, v))
print("translated", len(out), "missing", len(missing))
for m in missing[:60]:
    print("  ", m)
if not missing:
    with open(root + "/crates/dna-health/data/conditions/it.tsv", "w", encoding="utf-8", newline="\n") as fh:
        for k, v in out:
            fh.write(f"{k}\t{v}\n")
    print("written")
