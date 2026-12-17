import json, os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
es = json.load(open(os.path.join(root, "ui/src/i18n/populations/es.json"), encoding="utf-8"))
tr = {}
for line in open(os.path.join(here, "pop_out.txt"), encoding="utf-8").read().split("\n"):
    if line.strip():
        k, _, v = line.partition("|")
        tr[k] = v.strip()
miss = [k for k in es if k not in tr]
extra = [k for k in tr if k not in es]
print("missing", miss, "extra", extra)
out = {k: tr[k] for k in es if k in tr}
assert not miss and all(v for v in out.values())
txt = json.dumps(out, ensure_ascii=False, indent=2) + "\n"
open(os.path.join(root, "ui/src/i18n/populations/he.json"), "wb").write(txt.encode("utf-8"))
print("written", len(out))
