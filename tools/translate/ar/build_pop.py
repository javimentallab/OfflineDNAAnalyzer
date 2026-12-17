import json, os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
es = json.load(open(os.path.join(root, "ui/src/i18n/populations/es.json"), encoding="utf-8"))
raw = open(os.path.join(root, "ui/src/i18n/populations/es.json"), "rb").read().decode("utf-8")
tr = {}
for l in open(os.path.join(here, "pop_out.tsv"), encoding="utf-8").read().split("\n"):
    if l:
        k, v = l.split("\t")
        tr[k] = v
tr["Montenegrin"] = "المونتينيغريون"
miss = [k for k in es if k not in tr]; extra = [k for k in tr if k not in es]
print("missing", miss, "extra", extra, len(tr))
ar = {k: tr[k] for k in es}
txt = json.dumps(ar, ensure_ascii=False, indent=2) + "\n"
crlf = "\r\n" in raw
print("es CRLF:", crlf)
open(os.path.join(root, "ui/src/i18n/populations/ar.json"), "wb").write((txt.replace("\n", "\r\n") if crlf else txt).encode("utf-8"))
print("written", len(ar))
