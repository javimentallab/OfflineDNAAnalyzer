import json, glob, re, sys, os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, "..", "..", ".."))
en_path = os.path.join(root, "ui", "src", "i18n", "locales", "en.json")
raw = open(en_path, encoding="utf-8", newline="").read()
en = json.loads(raw)
NL = chr(10); BS = chr(92)

flat = []
def walk(o, p):
    if isinstance(o, dict):
        for k, v in o.items():
            walk(v, p + [k])
    else:
        flat.append((p, o))
walk(en, [])

tr = {}
for f in sorted(glob.glob(os.path.join(here, "ui_out_*.txt"))):
    for line in open(f, encoding="utf-8").read().split(NL):
        if not line.strip():
            continue
        i, _, t = line.partition(chr(9))
        tr[int(i)] = t.replace(BS + "n", NL)

oldp = json.load(open(os.path.join(here, "ui_paths.json")))
byold = {".".join(map(str, oldp[i])): t for i, t in tr.items()}
newk = json.load(open(os.path.join(here, "newkeys.json"), encoding="utf-8"))
byold.update(newk)
tr = {}
for i, (p, v) in enumerate(flat):
    k = ".".join(map(str, p))
    if k in byold:
        tr[i] = byold[k]
missing = [i for i in range(len(flat)) if i not in tr]
print("entries", len(flat), "translated", len(tr), "missing", len(missing), missing[:20])

# set values
def setp(d, p, v):
    for k in p[:-1]:
        d = d[k]
    d[p[-1]] = v

import copy
ja = copy.deepcopy(en)
tok = re.compile(r"\{\{[^}]+\}\}|</?\d+/?>")
problems = 0
for i, (p, v) in enumerate(flat):
    if i not in tr:
        continue
    t = tr[i]
    if not t.strip():
        print("EMPTY", i); problems += 1
    a = sorted(tok.findall(v)); b = sorted(tok.findall(t))
    if a != b:
        print("PLACEHOLDER", i, p, a, b); problems += 1
    setp(ja, p, t)

# drop _one keys (ja only needs _other)
def drop(d):
    if isinstance(d, dict):
        for k in list(d.keys()):
            if k.endswith("_one") and (k[:-4] + "_other") in d:
                del d[k]
            else:
                drop(d[k])
drop(ja)

out = json.dumps(ja, ensure_ascii=False, indent=2)
open(os.path.join(root, "ui", "src", "i18n", "locales", "ja.json"), "w", encoding="utf-8", newline="").write(out.replace(NL, chr(13) + chr(10)) + (chr(13) + chr(10) if raw.endswith(NL) else ""))
print("problems", problems)
print("raw ends with newline", raw.endswith(NL), "uses CRLF", chr(13) + NL in raw, "ensure_ascii?", "\\u" in raw)
