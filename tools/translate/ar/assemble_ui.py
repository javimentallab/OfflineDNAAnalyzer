import json, os, re, glob, sys
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
en_path = os.path.join(root, "ui/src/i18n/locales/en.json")
raw_en = open(en_path, "rb").read().decode("utf-8")
en = json.loads(raw_en)
auto = json.load(open(os.path.join(here, "auto.json"), encoding="utf-8"))
todo = json.load(open(os.path.join(here, "todo_keys.json"), encoding="utf-8"))
groups = json.load(open(os.path.join(here, "groups.json"), encoding="utf-8"))
gname = {v: k for k, v in groups.items()}
HEAD = re.compile(r"^(\d+|P\d+\.(?:zero|one|two|few|many|other))\|")
tr = {}
def readfile(f, store, key_ok=lambda k: True):
    cur = None
    for line in open(f, encoding="utf-8", newline="").read().split("\n"):
        line = line.rstrip("\r")
        m = HEAD.match(line)
        if m:
            k = m.group(1)
            if k in store: sys.exit(f"duplicate id {k} in {f}")
            store[k] = line[m.end():]; cur = k
        elif line == "":
            continue
        else:
            if cur is None: sys.exit(f"{f}: orphan line")
            store[cur] += "\\n" + line
for f in sorted(glob.glob(os.path.join(here, "ui_out_*.txt"))):
    readfile(f, tr)
tr = {k: v.replace("\\n", "\n") for k, v in tr.items()}
# input ids -> key
flat_en = {}
def walk(x, p=()):
    if isinstance(x, dict):
        for k, v in x.items():
            yield from walk(v, p + (k,))
    else:
        yield ".".join(p), x
fe = dict(walk(en))
flat = {}
missing = []
for i, k in enumerate(todo):
    if k.startswith("P") and "." in k and k[1:].split(".")[0].isdigit():
        continue
    if str(i) in tr: flat[k] = tr[str(i)]
    else: missing.append(i)
FORMS = ["zero", "one", "two", "few", "many", "other"]
for n in range(len(groups)):
    base = gname[n]
    for f in FORMS:
        if f"P{n}.{f}" in tr: flat[f"{base}_{f}"] = tr[f"P{n}.{f}"]
        else: missing.append(f"P{n}.{f}")
print("missing", len(missing), missing[:15])
flat.update(auto)
dp = os.path.join(here, "ui_delta_out.txt")
if os.path.exists(dp):
    d = {}
    for line in open(dp, encoding="utf-8", newline="").read().split("\n"):
        line = line.rstrip("\r")
        if line:
            k, _, t = line.partition("|"); d[k] = t.replace("\\n", "\n")
    flat.update(d)
bases = set(groups)
def build(node, p=()):
    out = {}
    for k, v in node.items():
        key = ".".join(p + (k,))
        if isinstance(v, dict):
            sub = build(v, p + (k,))
            out[k] = sub
        else:
            out[k] = v
    # plurals: rebuild
    res = {}
    for k, v in out.items():
        if isinstance(node[k], dict):
            res[k] = v; continue
        key = ".".join(p + (k,))
        m = re.match(r"^(.*)_(one|other)$", k)
        pk = ".".join(p + (m.group(1),)) if m else None
        if m and pk in bases:
            if m.group(2) == "one":
                for f in FORMS:
                    res[f"{m.group(1)}_{f}"] = flat.get(f"{pk}_{f}", "")
            continue
        res[k] = flat.get(key, v)
    return res
ar = build(en)
def walk2(x, p=()):
    if isinstance(x, dict):
        for k, v in x.items():
            yield from walk2(v, p + (k,))
    else:
        yield ".".join(p), x
a = dict(walk(en)); b = dict(walk2(ar))
ph = lambda s: sorted(re.findall(r"\{\{[^}]*\}\}|</?\d+/?>|<[^>]+>", s))
bad = 0
for k in b:
    base_k = k
    m = re.match(r"^(.*)_(zero|one|two|few|many|other)$", k)
    ref = a.get(k)
    if ref is None and m and m.group(1) in bases:
        ref = a[m.group(1) + "_other"]
        # placeholders may legitimately omit {{count}} in singular forms (one/two/zero): only check subset
        pb = ph(b[k]); pa = ph(ref)
        if m.group(2) in ("zero","one","two"):
            if not set(pb) <= set(pa) | set(ph(a[m.group(1)+"_one"])): print("PH-PLURAL", k, pa, pb); bad += 1
        elif pa != pb: print("PH-PLURAL", k, pa, pb); bad += 1
        if not b[k].strip(): print("EMPTY", k); bad += 1
        continue
    if ref is None: print("EXTRA", k); bad += 1; continue
    if ph(ref) != ph(b[k]): print("PLACEHOLDER", k, ph(ref), ph(b[k])); bad += 1
    if not b[k].strip(): print("EMPTY", k); bad += 1
    if ref.count("\n") != b[k].count("\n"): print("NEWLINES", k, ref.count("\n"), b[k].count("\n")); bad += 1
nonplural_en = [k for k in a if not (re.match(r"^(.*)_(one|other)$", k) and re.match(r"^(.*)_(one|other)$", k).group(1) in bases)]
for k in nonplural_en:
    if k not in b: print("MISSINGKEY", k); bad += 1
same = [k for k in a if k in b and a[k] == b[k] and re.search(r"[A-Za-z]{4,}", a[k]) and k not in auto]
print("still english:", len(same), same[:15])
print("problems", bad)
if "--write" in sys.argv:
    out = os.path.join(root, "ui/src/i18n/locales/ar.json")
    txt = json.dumps(ar, ensure_ascii=False, indent=2) + "\n"
    open(out, "wb").write(txt.replace("\n", "\r\n").encode("utf-8"))
    print("written", out, len(txt))
re_en = json.dumps(en, ensure_ascii=False, indent=2) + "\n"
print("en format identical:", re_en.replace("\n", "\r\n") == raw_en)
