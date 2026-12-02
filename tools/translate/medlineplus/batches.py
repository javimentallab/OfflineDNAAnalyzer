"""Split the English beginnings of MedlinePlus into batches to translate, each with the names of
the diseases it mentions as the program already translates them (data/conditions/<lang>.tsv).

Usage: python -I -X utf8 tools/translate/medlineplus/batches.py es leads.tsv [size]
`leads.tsv` is written by `write_leads_to_translate` (crates/dna-health/src/medline_lead.rs).
Writes <lang>/in_NN.tsv (`key<TAB>english`) and <lang>/glossary_NN.tsv (`english<TAB>name`).
"""
import os
import re
import sys

lang, leads = sys.argv[1], sys.argv[2]
size = int(sys.argv[3]) if len(sys.argv) > 3 else 250
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
names = {}
for line in open(os.path.join(root, "crates", "dna-health", "data", "conditions", f"{lang}.tsv"), encoding="utf-8"):
    en, _, tr = line.rstrip("\n").partition("\t")
    if tr and len(en) >= 6:
        names[en.lower()] = (en, tr)
rows = [l.rstrip("\n").split("\t") for l in open(leads, encoding="utf-8") if l.strip()]
out = os.path.join(here, lang)
os.makedirs(out, exist_ok=True)
for b in range(0, len(rows), size):
    n = b // size
    part = rows[b : b + size]
    with open(os.path.join(out, f"in_{n:02d}.tsv"), "w", encoding="utf-8", newline="\n") as f:
        for key, _fp, text in part:
            f.write(f"{key}\t{text}\n")
    blob = " ".join(t for _k, _f, t in part).lower()
    found = {}
    for low, (en, tr) in names.items():
        if low in blob and re.search(r"(?<![\w-])" + re.escape(low) + r"(?![\w-])", blob):
            found[low] = (en, tr)
    with open(os.path.join(out, f"glossary_{n:02d}.tsv"), "w", encoding="utf-8", newline="\n") as f:
        for en, tr in sorted(found.values(), key=lambda x: x[0].lower()):
            f.write(f"{en}\t{tr}\n")
    print(f"in_{n:02d}: {len(part)} texts, {len(found)} names")
