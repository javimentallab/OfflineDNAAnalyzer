"""Pad rows that lost their trailing empty columns (the editor strips trailing tabs)."""
import os

root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
for rel, n in (("crates/dna-health/data/defences/th.tsv", 10), ("crates/dna-haplo/data/origins/th.tsv", 5)):
    p = os.path.join(root, rel)
    out = []
    for line in open(p, encoding="utf-8", newline="").read().split("\n"):
        if line and not line.startswith("#"):
            parts = line.split("\t")
            parts += [""] * (n - len(parts))
            line = "\t".join(parts)
        out.append(line)
    open(p, "w", encoding="utf-8", newline="").write("\n".join(out))
    print("padded", rel)
