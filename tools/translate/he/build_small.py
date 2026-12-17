import os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
sec = {}
cur = None
for line in open(os.path.join(here, "small_out.txt"), encoding="utf-8").read().split("\n"):
    if line.startswith("#") and line[1:].replace("_", "").isalpha() and " " not in line:
        cur = line[1:]; sec[cur] = []
    elif line.strip() and cur:
        sec[cur].append(line)

# traits
p = os.path.join(root, "crates/dna-polygenic/data/traits/")
rows = [l.split("\t") for l in open(p + "es.tsv", encoding="utf-8").read().split("\n") if l]
tr = dict(l.split("|", 1) for l in sec["traits"])
out = []
for r in rows:
    assert r[0] in tr, r[0]
    out.append("\t".join([r[0], tr[r[0]]] + r[2:]))
assert len(tr) == len(rows)
open(p + "he.tsv", "wb").write(("\n".join(out) + "\n").encode("utf-8"))
print("traits", len(out))

# gwas
p = os.path.join(root, "crates/dna-traits/data/gwas/")
lines = open(p + "es.tsv", encoding="utf-8").read().split("\n")
tr = dict(l.split("|", 1) for l in sec["gwas"])
hdr = iter(sec["gwas_header"])
out = []
n = 0
for l in lines:
    if not l:
        continue
    if l.startswith("#"):
        out.append(next(hdr)); continue
    k = l.split("\t")[0]
    out.append(k + "\t" + tr[k]); n += 1
assert n == len(tr), (n, len(tr))
open(p + "he.tsv", "wb").write(("\n".join(out) + "\n").encode("utf-8"))
print("gwas", n)
