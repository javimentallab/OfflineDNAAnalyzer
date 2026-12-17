"""Join the translated chunks into ui/src/i18n/locales/fr.json and validate it against en.json."""
import json, os, re, glob, sys
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
en_path = os.path.join(root, "ui/src/i18n/locales/en.json")
raw_en = open(en_path, "rb").read().decode("utf-8")
en = json.loads(raw_en)
auto = json.load(open(os.path.join(here, "auto.json"), encoding="utf-8"))
todo = json.load(open(os.path.join(here, "todo_keys.json"), encoding="utf-8"))

tr = {}
for f in sorted(glob.glob(os.path.join(here, "ui_out_*.txt"))):
    for line in open(f, encoding="utf-8", newline="").read().split("\n"):
        line = line.rstrip("\r")
        if not line:
            continue
        i, _, t = line.partition("|")
        if not i.isdigit():
            sys.exit(f"{f}: bad line {line[:60]!r}")
        i = int(i)
        if i in tr:
            sys.exit(f"duplicate id {i}")
        tr[i] = t.replace("\\n", "\n")
missing = [i for i in range(len(todo)) if i not in tr]
print("translated", len(tr), "of", len(todo), "missing", len(missing), missing[:10])

FIX = [(" de Origines", " d’Origines"), ("la suxaméthonium", "le suxaméthonium"), ("de Extras", "d’Extras"),
       ("la succinylcholine", "la succinylcholine")]
def french(t):
    for a, b in FIX:
        t = t.replace(a, b)
    t = re.sub(r" ([;:?!»])", " \\1", t)
    t = re.sub(r"« ", "« ", t)
    return t

flat = {}
for i, k in enumerate(todo):
    if i in tr:
        flat[k] = french(tr[i])
flat.update(auto)
dp = os.path.join(here, "ui_delta_out.txt")
if os.path.exists(dp):
    for line in open(dp, encoding="utf-8", newline="").read().split("\n"):
        line = line.rstrip("\r")
        if line:
            k, _, t = line.partition("|")
            flat[k] = french(t.replace("\\n", "\n"))

def build(node, p=()):
    out = {}
    for k, v in node.items():
        key = ".".join(p + (k,))
        if isinstance(v, dict):
            out[k] = build(v, p + (k,))
        else:
            out[k] = flat.get(key, v)
    return out

fr = build(en)

# validation
def walk(x, p=()):
    if isinstance(x, dict):
        for k, v in x.items():
            yield from walk(v, p + (k,))
    else:
        yield ".".join(p), x
a = dict(walk(en)); b = dict(walk(fr))
ph = lambda s: sorted(re.findall(r"\{\{[^}]*\}\}|</?\d+/?>|<[^>]+>", s))
bad = 0
for k in a:
    if k in todo_set if False else False:
        pass
    if ph(a[k]) != ph(b[k]):
        print("PLACEHOLDER", k, ph(a[k]), ph(b[k])); bad += 1
    if not b[k].strip():
        print("EMPTY", k); bad += 1
    if a[k].count("\n") != b[k].count("\n"):
        print("NEWLINES", k); bad += 1
same = [k for k in a if a[k] == b[k] and re.search(r"[A-Za-z]{4,}", a[k]) and k not in auto]
print("still english:", len(same), same[:15])
print("problems", bad)
if "--write" in sys.argv:
    out = os.path.join(root, "ui/src/i18n/locales/fr.json")
    txt = json.dumps(fr, ensure_ascii=False, indent=2) + "\n"
    open(out, "wb").write(txt.replace("\n", "\r\n").encode("utf-8"))
    print("written", out, len(txt))
# does json.dumps reproduce en.json exactly?
re_en = json.dumps(en, ensure_ascii=False, indent=2) + "\n"
print("en format identical:", re_en.replace("\n", "\r\n") == raw_en)
