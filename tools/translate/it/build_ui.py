"""Joins the translated chunks (ui_out/out_*.txt, by position in ui_leaves.json) and the extra keys
(ui_extra.tsv, by key) into ui/src/i18n/locales/it.json, in the order and nesting of en.json.
Usage: python -I -X utf8 tools/translate/it/build_ui.py
"""
import glob
import json
import os
import re

here = os.path.dirname(os.path.abspath(__file__))
os.chdir(here)
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
raw = open(root + "/ui/src/i18n/locales/en.json", "rb").read()
en = json.loads(raw.decode("utf-8"))
leaves = json.load(open("ui_leaves.json", encoding="utf-8"))
tr = {}
for f in sorted(glob.glob("ui_out/out_*.txt")):
    for ln in open(f, encoding="utf-8", newline="").read().split("\n"):
        if ln == "":
            continue
        ln = ln.rstrip("\r")
        i, _, v = ln.partition("\t")
        i = int(i)
        if i in tr:
            print("dup", i)
        tr[i] = v.replace("⏎", "\n")
bykey = {k: tr[i] for i, (k, v) in enumerate(leaves) if i in tr}
for ln in open("ui_extra.tsv", encoding="utf-8").read().split("\n"):
    if ln.strip():
        k, _, v = ln.partition("\t")
        bykey[k] = v.replace("⏎", "\n")


def walk(o, p):
    if isinstance(o, dict):
        return {k: walk(v, p + [k]) for k, v in o.items()}
    key = ".".join(p)
    if key not in bykey:
        print("MISSING KEY", key, repr(o[:80]))
        return o
    return bykey[key]


out = walk(en, [])
s = json.dumps(out, ensure_ascii=False, indent=2) + "\n"
s = s.replace("\n", "\r\n")
dest = root + "/ui/src/i18n/locales/it.json"
open(dest, "w", encoding="utf-8", newline="").write(s)
print("written", dest, len(s))
