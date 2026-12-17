import json, os, re
root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
d = os.path.join(root, "ui", "src", "i18n", "places")
raw = open(os.path.join(d, "sv.json"), "rb").read()
assert b"\r" not in raw and not raw.startswith(b"\xef\xbb\xbf")
sv = json.loads(raw.decode("utf-8")); es = json.load(open(os.path.join(d, "es.json"), encoding="utf-8"))
assert list(sv) == list(es), "keys/order differ"
bad = [k for k, v in sv.items() if not v.strip() or "\t" in v or "\n" in v]
assert not bad, bad[:5]
def n(t): return t.count("(") - t.count(")"), t.count(",") if "(" in t else 0
mism = [k for k in sv if n(sv[k])[0] != n(k)[0] or (k.count(",") != sv[k].count(","))]
print(len(sv), "keys ok; paren/comma mismatches:", len(mism), mism[:5])
