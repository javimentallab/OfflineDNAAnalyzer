import os, re
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
es_path = os.path.join(root, "crates/dna-health/data/fda/es.tsv")
rows = [l.split("\t") for l in open(es_path, encoding="utf-8").read().split("\n") if l]
tr = {}
for l in open(os.path.join(here, "fda_out.txt"), encoding="utf-8").read().split("\n"):
    if l:
        i, _, t = l.partition("|")
        tr[int(i)] = t.replace("‎", "").replace("​", "")
tr[30] = "إردافيتينيب"
tr[51] = "ناتيغلينيد"
assert sorted(tr) == list(range(len(rows))), (len(tr), len(rows))
out = []
for i, (k, v) in enumerate(rows):
    t = tr[i]
    assert "\t" not in t and t.strip()
    assert not re.search(r"[가-힯]", t)
    out.append(k + "\t" + t)
open(os.path.join(root, "crates/dna-health/data/fda/ar.tsv"), "wb").write(("\n".join(out) + "\n").encode("utf-8"))
print("written", len(out))
