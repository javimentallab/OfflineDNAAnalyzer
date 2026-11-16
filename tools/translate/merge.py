"""Join the translated chunks of one language into the table shipped with the program.

Usage: python -I -X utf8 tools/translate/merge.py es
Names that are the same in both languages are kept: they count as translated.
"""
import glob
import os
import sys

lang = sys.argv[1]
here = os.path.dirname(os.path.abspath(__file__))
rows = {}
bad = 0
for f in sorted(glob.glob(os.path.join(here, lang, "out_*.tsv"))):
    for line in open(f, encoding="utf-8"):
        line = line.rstrip("\n")
        if not line:
            continue
        parts = line.split("\t")
        if len(parts) != 2 or not parts[1].strip():
            bad += 1
            continue
        en, tr = parts[0].strip(), parts[1].strip()
        rows.setdefault(en.lower(), (en, tr))
out = os.path.join(here, "..", "..", "crates", "dna-health", "data", "conditions", f"{lang}.tsv")
with open(out, "w", encoding="utf-8", newline="\n") as fh:
    for en, tr in sorted(rows.values(), key=lambda r: r[0].lower()):
        fh.write(f"{en}\t{tr}\n")
print(f"{lang}: {len(rows)} translations, {bad} bad lines -> {os.path.normpath(out)}")
