import os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
src = open(os.path.join(root, "crates/dna-health/data/fda/es.tsv"), encoding="utf-8").read().split("\n")
rows = [l for l in src if l]
tr = {}
for line in open(os.path.join(here, "fda_out.txt"), encoding="utf-8").read().split("\n"):
    if line.strip():
        i, _, t = line.partition("|")
        tr[int(i)] = t.strip()
assert sorted(tr) == list(range(1, len(rows) + 1)), (len(rows), len(tr))
out = []
for n, r in enumerate(rows, 1):
    key = r.split("\t")[0]
    assert "\t" not in tr[n] and tr[n]
    out.append(key + "\t" + tr[n])
open(os.path.join(root, "crates/dna-health/data/fda/he.tsv"), "wb").write(("\n".join(out) + "\n").encode("utf-8"))
print("fda rows", len(out))
