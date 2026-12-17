import json, os, re, glob, sys
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
raw_en = open(os.path.join(root, "ui/src/i18n/locales/en.json"), "rb").read().decode("utf-8")
en = json.loads(raw_en)
auto = json.load(open(os.path.join(here, "auto.json"), encoding="utf-8"))
todo = json.load(open(os.path.join(here, "todo_keys.json"), encoding="utf-8"))
tr = {}
for f in sorted(glob.glob(os.path.join(here, "ui_out_*.txt"))):
    for line in open(f, encoding="utf-8", newline="").read().split("\n"):
        line = line.rstrip("\r")
        if not line: continue
        i, _, t = line.partition("|")
        if not i.isdigit(): sys.exit(f"{f}: bad line {line[:60]!r}")
        i = int(i)
        if i in tr: sys.exit(f"duplicate id {i}")
        tr[i] = t.replace("\\n", "\n")
missing = [i for i in range(len(todo)) if i not in tr]
print("translated", len(tr), "of", len(todo), "missing", len(missing), missing[:10])
flat = dict(auto)
for i, k in enumerate(todo):
    if i in tr: flat[k] = tr[i]
OVR = {"nav.extras": "תוספות"}
dp = os.path.join(here, "ui_delta_out.txt")
if os.path.exists(dp):
    for line in open(dp, encoding="utf-8", newline="").read().split("\n"):
        line = line.rstrip("\r")
        if line:
            k, _, t = line.partition("|"); flat[k] = t.replace("\\n", "\n")
def build(node, p=()):
    out = {}
    for k, v in node.items():
        key = ".".join(p + (k,))
        if isinstance(v, dict): out[k] = build(v, p + (k,))
        else:
            out[k] = flat.get(key, v)
            if k.endswith("_one") and key[:-4] + "_two" in flat:
                out[k[:-4] + "_two"] = flat[key[:-4] + "_two"]
    return out
he = build(en)
def walk(x, p=()):
    if isinstance(x, dict):
        for k, v in x.items(): yield from walk(v, p + (k,))
    else: yield ".".join(p), x
a = dict(walk(en)); b = dict(walk(he))
ph = lambda s: sorted(re.findall(r"\{\{[^}]*\}\}|</?\d+/?>|<[^>]+>", s))
bad = 0
for k in b:
    src = a.get(k)
    if src is None:
        src = a[k[:-4] + "_other"]  # _two
    if ph(src) != ph(b[k]): print("PLACEHOLDER", k, ph(src), ph(b[k])); bad += 1
    if not b[k].strip(): print("EMPTY", k); bad += 1
    if src.count("\n") != b[k].count("\n"): print("NEWLINES", k); bad += 1
same = [k for k in a if k in b and a[k] == b[k] and re.search(r"[A-Za-z]{4,}", a[k])]
print("still english:", len(same), same)
print("problems", bad)
if "--write" in sys.argv:
    out = os.path.join(root, "ui/src/i18n/locales/he.json")
    txt = json.dumps(he, ensure_ascii=False, indent=2) + "\n"
    open(out, "wb").write(txt.replace("\n", "\r\n").encode("utf-8"))
    print("written", out, len(txt))
print("en format identical:", (json.dumps(en, ensure_ascii=False, indent=2) + "\n").replace("\n", "\r\n") == raw_en)
