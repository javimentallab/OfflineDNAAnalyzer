"""Join the translated batches of one language into the table shipped with the program, with the
fingerprint of each English beginning, and check them against the English.

Usage: python -I -X utf8 tools/translate/medlineplus/merge.py es leads.tsv
Reads <lang>/out_NN.tsv (`key<TAB>translation`); writes crates/dna-health/data/medlineplus/<lang>.tsv.
Lists the texts missing, those whose numbers or gene names differ from the English, and those with
English words left; a text in a line of <lang>/skip.txt is left out (shown in English).
"""
import glob
import os
import re
import sys

lang, leads = sys.argv[1], sys.argv[2]
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
src = {}
for line in open(leads, encoding="utf-8"):
    if line.strip():
        key, fp, text = line.rstrip("\n").split("\t")
        src[key] = (fp, text)
skip = set()
skip_file = os.path.join(here, lang, "skip.txt")
if os.path.exists(skip_file):
    skip = {l.strip() for l in open(skip_file, encoding="utf-8") if l.strip() and not l.startswith("#")}
tr = {}
bad = []
for f in sorted(glob.glob(os.path.join(here, lang, "out_*.tsv"))):
    for line in open(f, encoding="utf-8"):
        line = line.rstrip("\n").rstrip("\r")
        if not line.strip():
            continue
        parts = line.split("\t")
        if len(parts) != 2 or parts[0] not in src or not parts[1].strip():
            bad.append(f"{os.path.basename(f)}: {line[:80]}")
            continue
        tr[parts[0]] = parts[1].strip()

NUM = re.compile(r"\d{1,3}(?:[ \u00a0.,]\d{3})+(?!\d)|\d+(?:[.,]\d+)*")
# Gene and protein symbols: capitals with digits or several capitals (CFTR, NaV1.8, BRCA1).
SYM = re.compile(r"\b[A-Z][A-Za-z]*[0-9][A-Z0-9]*\b|\b[A-Z]{3,}[0-9]*\b")
# Acronyms of diseases with an established Spanish one (ALS -> ELA), not gene names.
ACRONYMS = {"ALS", "ADHD", "ASD", "ARVC", "MDS", "BFNS", "AML", "ALL", "CLL", "CML", "COPD", "SIDS", "HIV", "AIDS", "DNA", "RNA", "mRNA", "MRI", "CNS", "IVF"}
ENGLISH = re.compile(r"\b(the|and|which|with|that|this|these|is|are|of|called|provides|instructions|gene provides|condition|disorder|people|affected|making)\b", re.I)


def numbers(s):
    return sorted(re.sub(r"[ \u00a0.,]", "", n) for n in NUM.findall(s))


problems = {"numbers": [], "symbols": [], "english": []}
for key, t in sorted(tr.items()):
    en = src[key][1]
    if numbers(en) != numbers(t):
        problems["numbers"].append(key)
    lost = sorted({x for x in SYM.findall(en) if x not in t and x not in ACRONYMS})
    if lost:
        problems["symbols"].append(f"{key} {lost}")
    if len(ENGLISH.findall(t)) >= 2:
        problems["english"].append(key)

missing = sorted(k for k in src if k not in tr and k not in skip)
out = os.path.join(root, "crates", "dna-health", "data", "medlineplus", f"{lang}.tsv")
n = 0
with open(out, "w", encoding="utf-8", newline="\n") as fh:
    for key in sorted(tr):
        if key in skip:
            continue
        fh.write(f"{key}\t{src[key][0]}\t{tr[key]}\n")
        n += 1
print(f"{lang}: {n} of {len(src)} translated -> {os.path.relpath(out, root)}")
print(f"missing: {len(missing)} {missing[:20]}")
print(f"bad lines: {len(bad)} {bad[:5]}")
for k, v in problems.items():
    print(f"{k}: {len(v)} {v[:30]}")
