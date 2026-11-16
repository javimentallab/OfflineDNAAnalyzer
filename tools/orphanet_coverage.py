"""How many ClinVar condition names (in the kept rows) get an official Orphanet name.

Usage: python -I -X utf8 tools/orphanet_coverage.py clinvar.vcf.gz orpha_xx.xml out_untranslated.txt
"""
import gzip
import re
import sys
import xml.etree.ElementTree as ET


def keep(sig, conf):
    s = sig.lower()
    if s.startswith("conflicting"):
        return "pathogenic" in conf.lower()
    return any(k in s for k in ["pathogenic", "risk", "protective", "affects", "association", "sensitivity"])


names = {}  # english name -> set of ids
with gzip.open(sys.argv[1], "rt", encoding="utf-8") as f:
    for line in f:
        if line.startswith("#"):
            continue
        info = dict(kv.split("=", 1) for kv in line.rstrip("\n").split("\t")[7].split(";") if "=" in kv)
        if not keep(info.get("CLNSIG", ""), info.get("CLNSIGCONF", "")):
            continue
        dn = info.get("CLNDN", "").split("|")
        db = info.get("CLNDISDB", "").split("|")
        for i, n in enumerate(dn):
            n = n.replace("_", " ")
            if not n or n in ("not provided", "not specified"):
                continue
            ids = names.setdefault(n, set())
            if i < len(db):
                for x in db[i].split(","):
                    ids.add(x.replace("MONDO:MONDO:", "MONDO:"))

orpha = {}
by_ref = {}
root = ET.parse(sys.argv[2]).getroot()
for d in root.iter("Disorder"):
    code = d.findtext("OrphaCode")
    name = d.findtext("Name")
    if not code or not name:
        continue
    orpha["Orphanet:" + code] = name
    for r in d.iter("ExternalReference"):
        src, ref = r.findtext("Source"), r.findtext("Reference")
        if src in ("OMIM", "MONDO"):
            key = f"{src}:{ref}" if src == "OMIM" else (ref if ref.startswith("MONDO:") else f"MONDO:{ref}")
            by_ref.setdefault(key, name)

hit = 0
untranslated = []
for n, ids in names.items():
    t = next((orpha[i] for i in ids if i in orpha), None) or next((by_ref[i] for i in ids if i in by_ref), None)
    if t:
        hit += 1
    else:
        untranslated.append(n)
print(f"{len(names)} names, {hit} with an official Orphanet name, {len(untranslated)} left")
with open(sys.argv[3], "w", encoding="utf-8") as f:
    f.write("\n".join(sorted(untranslated)) + "\n")
