import os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
d = os.path.join(root, "crates/dna-haplo/data/")
keys = []
for t in ("mt", "y"):
    for l in open(d + f"origins_{t}.tsv", encoding="utf-8").read().split("\n"):
        if l and not l.startswith("#"):
            keys.append((t, l.split("\t")[0]))
tr = {}
for l in open(os.path.join(here, "origins_out.txt"), encoding="utf-8").read().split("\n"):
    if l.strip():
        f = l.split("|")
        assert len(f) == 5, l[:50]
        tr[(f[0], f[1])] = f
assert list(tr) == keys, ([k for k in keys if k not in tr], [k for k in tr if k not in keys])
out = []
for k in keys:
    f = tr[k]
    assert f[2] and f[3]
    out.append("\t".join(f))
open(d + "origins/he.tsv", "wb").write(("\n".join(out) + "\n").encode("utf-8"))
print("origins", len(out))
