"""Check the small Thai tables against the reference ones (same keys, same columns, UTF-8 without BOM, LF)."""
import json
import os
import sys

root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
pairs = [
    ("crates/dna-health/data/fda", "es"),
    ("crates/dna-polygenic/data/traits", "es"),
    ("crates/dna-traits/data/gwas", "es"),
    ("crates/dna-archaic/data/effects", "en"),
    ("crates/dna-health/data/defences", "en"),
    ("crates/dna-history/data/texts", "en"),
]


def rows(path):
    raw = open(path, "rb").read()
    assert not raw.startswith(b"\xef\xbb\xbf"), "BOM " + path
    if path.endswith("th.tsv"):
        assert b"\r" not in raw, "CR " + path
    raw = raw.replace(b"\r\n", b"\n")
    out = []
    for line in raw.decode("utf-8").split("\n"):
        if not line or line.startswith("#"):
            continue
        out.append(line.split("\t"))
    return out


ok = True
for d, ref in pairs:
    a = rows(os.path.join(root, d, ref + ".tsv"))
    b = rows(os.path.join(root, d, "th.tsv"))
    ka = [r[0] for r in a]
    kb = [r[0] for r in b]
    bad = [r[0] for r, s in zip(a, b) if len(r) != len(s)]
    empty = [r[0] for r in b if any(not c.strip() for c in r[:2])]
    same = ka == kb
    print(f"{d}: ref {len(a)} th {len(b)} keys_equal={same} cols {sorted({len(r) for r in a})} vs {sorted({len(r) for r in b})} badcols={bad[:3]} empty={empty[:3]}")
    if not same or bad:
        ok = False
        print("  missing:", [k for k in ka if k not in kb][:5], "extra:", [k for k in kb if k not in ka][:5])

for kind, f in (("mt", "origins_mt.tsv"), ("y", "origins_y.tsv")):
    src = [l.rstrip("\n").split("\t") for l in open(os.path.join(root, "crates/dna-haplo/data", f), encoding="utf-8") if l.strip() and not l.startswith("#")]
    th = [l.rstrip("\n").split("\t") for l in open(os.path.join(root, "crates/dna-haplo/data/origins/th.tsv"), encoding="utf-8") if l.strip()]
    th = [r for r in th if r[0] == kind]
    good = [r[0] for r in src] == [r[1] for r in th] and sorted({len(r) for r in th}) == [5]
    ok = ok and good
    print(f"origins {kind}: src {len(src)} th {len(th)} ok={good}")

es = json.load(open(os.path.join(root, "ui/src/i18n/populations/es.json"), encoding="utf-8"))
th = json.load(open(os.path.join(root, "tools/translate/th/populations.json"), encoding="utf-8"))
good = list(es) == list(th) and all(v.strip() for v in th.values())
ok = ok and good
print("populations", len(es), len(th), good)
sys.exit(0 if ok else 1)
