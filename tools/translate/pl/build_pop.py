"""pop_out.tsv (key TAB name) -> ui/src/i18n/populations/pl.json, same keys and layout as es.json; validates."""
import json, os

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
es = json.load(open(os.path.join(root, "ui/src/i18n/populations/es.json"), encoding="utf-8"))
tr = {}
for line in open(os.path.join(here, "pop_out.tsv"), encoding="utf-8"):
    line = line.rstrip("\n")
    if line:
        k, v = line.split("\t")
        tr[k] = v
assert set(tr) == set(es), (set(es) - set(tr), set(tr) - set(es))
assert all(v.strip() for v in tr.values())
out = {k: tr[k] for k in es}
text = json.dumps(out, indent=2, ensure_ascii=False)
# same layout as es.json: two-space indent, LF, trailing newline
with open(os.path.join(root, "ui/src/i18n/populations/pl.json"), "w", encoding="utf-8", newline="\n") as fh:
    fh.write(text + "\n")
print(len(out), "populations")
