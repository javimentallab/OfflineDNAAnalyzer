import os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
sec = {}
cur = None
for fn in ("tables_out.txt", "tables2_out.txt", "tables3_out.txt"):
    for line in open(os.path.join(here, fn), encoding="utf-8").read().split("\n"):
        if line.startswith("#") and " " not in line and len(line) > 1:
            cur = line[1:]; sec.setdefault(cur, [])
        elif line.strip() and cur:
            sec[cur].append(line)

def build(path_en, hdr_key, key, dest):
    en_lines = open(os.path.join(root, path_en), encoding="utf-8").read().split("\n")
    rows = [l.split("\t") for l in en_lines if l and not l.startswith("#")]
    tr = {}
    for l in sec[key]:
        f = l.split("||")
        tr[f[0]] = f
    out = list(sec[hdr_key])
    assert len(out) == 1, out
    for r in rows:
        f = tr[r[0]]
        assert len(f) == len(r), (r[0], len(f), len(r))
        for x in f:
            assert "\t" not in x
        if len(r) > 1:
            assert all(f[1:len(r) - 1]), r[0]
        out.append("\t".join(f))
    assert len(tr) == len(rows)
    open(os.path.join(root, dest), "wb").write(("\n".join(out) + "\n").encode("utf-8"))
    print(dest, len(rows))

build("crates/dna-health/data/defences/en.tsv", "defences_header", "defences", "crates/dna-health/data/defences/he.tsv")
build("crates/dna-archaic/data/effects/en.tsv", "archaic_header", "archaic", "crates/dna-archaic/data/effects/he.tsv")
build("crates/dna-history/data/texts/en.tsv", "history_header", "history", "crates/dna-history/data/texts/he.tsv")
