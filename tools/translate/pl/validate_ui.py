"""Checks the Polish interface file against en.json: keys, {{placeholders}}, <n> tags, empty values, plural forms."""
import json, os, re, sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
en = json.load(open(os.path.join(root, "ui/src/i18n/locales/en.json"), encoding="utf-8"))
pl = json.load(open(os.path.join(root, "ui/src/i18n/locales/pl.json"), encoding="utf-8"))
raw = open(os.path.join(root, "ui/src/i18n/locales/pl.json"), "rb").read()
assert raw[:3] != b"\xef\xbb\xbf" and b"\r\n" in raw and b"\n" not in raw.replace(b"\r\n", b""), "line endings / BOM"

tok = re.compile(r"\{\{[^}]+\}\}|</?\d+/?>")
bad = 0


def flat(o, p=()):
    for k, v in o.items():
        if isinstance(v, dict):
            yield from flat(v, p + (k,))
        else:
            yield p + (k,), v


E = dict(flat(en))
P = dict(flat(pl))
plural = re.compile(r"^(.*)_(one|few|many|other)$")
bases = {}
for k in P:
    m = plural.match(k[-1])
    if m:
        bases.setdefault(k[:-1] + (m.group(1),), set()).add(m.group(2))
for b, forms in bases.items():
    if forms != {"one", "few", "many", "other"}:
        print("incomplete plural", b, forms); bad += 1
exp = set()
for k in E:
    m = re.match(r"^(.*)_(one|other)$", k[-1])
    if m and k[:-1] + (m.group(1) + "_one",) in E and k[:-1] + (m.group(1) + "_other",) in E:
        for f in ("one", "few", "many", "other"):
            exp.add(k[:-1] + (f"{m.group(1)}_{f}",))
    else:
        exp.add(k)
if set(P) != exp:
    print("key mismatch", list(set(P) ^ exp)[:10]); bad += 1
same = 0
for k, v in P.items():
    if not v.strip():
        print("empty", k); bad += 1
    src = E.get(k)
    if src is None:
        m = plural.match(k[-1])
        src = E.get(k[:-1] + (m.group(1) + ("_one" if m.group(2) in ("one",) else "_other"),))
    if src is not None:
        if sorted(tok.findall(src)) != sorted(tok.findall(v)):
            print("tokens differ", "/".join(k), tok.findall(src), tok.findall(v)); bad += 1
        if v == src and len(v) > 25:
            same += 1
print(f"{len(P)} values, {bad} problems, {same} long values still identical to English (untranslated)")
