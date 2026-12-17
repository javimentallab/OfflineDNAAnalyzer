import json
import os

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
P = root + "/ui/src/i18n/populations/"
raw = open(P + "es.json", "rb").read()
es = json.loads(raw.decode("utf-8"))
print("es CRLF:", b"\r\n" in raw, "roundtrip:", json.dumps(es, ensure_ascii=False, indent=2) + "\n" == raw.decode("utf-8").replace("\r\n", "\n"))
tr = {}
for ln in open(here + "/populations_it.tsv", encoding="utf-8").read().split("\n"):
    if ln.strip():
        k, v = ln.split("\t")
        tr[k] = v
miss = [k for k in es if k not in tr]
extra = [k for k in tr if k not in es]
print("missing", miss, "extra", extra)
out = {k: tr[k] for k in es}
open(P + "it.json", "w", encoding="utf-8", newline="\n").write(json.dumps(out, ensure_ascii=False, indent=2) + "\n")
print(len(out))
