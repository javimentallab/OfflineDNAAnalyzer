"""Show the English and the translation of some keys: python -I -X utf8 show.py es leads.tsv key..."""
import glob, os, sys
lang, leads, keys = sys.argv[1], sys.argv[2], sys.argv[3:]
here = os.path.dirname(os.path.abspath(__file__))
src = {l.split("\t")[0]: l.rstrip("\n").split("\t")[2] for l in open(leads, encoding="utf-8") if l.strip()}
tr = {}
for f in glob.glob(os.path.join(here, lang, "out_*.tsv")):
    for l in open(f, encoding="utf-8"):
        if "\t" in l:
            k, t = l.rstrip("\n").split("\t", 1)
            tr[k] = t
for k in keys:
    print(f"## {k}\nEN {src.get(k)}\n{lang.upper()} {tr.get(k)}\n")
