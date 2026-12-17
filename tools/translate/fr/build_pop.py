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
miss = [k for k in es if k not in tr]; extra = [k for k in tr if k not in es]
print("missing", miss, "extra", extra, len(tr))
fr = {k: tr[k] for k in es}
txt = json.dumps(fr, ensure_ascii=False, indent=2) + "\n"
crlf = "\r\n" in raw
print("es uses CRLF:", crlf, "es format identical:", json.dumps(es, ensure_ascii=False, indent=2) + "\n" == raw.replace("\r\n", "\n"))
open(os.path.join(root, "ui/src/i18n/populations/fr.json"), "wb").write((txt.replace("\n", "\r\n") if crlf else txt).encode("utf-8"))
