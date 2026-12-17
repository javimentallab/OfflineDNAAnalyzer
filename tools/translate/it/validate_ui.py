import json
import os
import re

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
L = root + "/ui/src/i18n/locales/"
raw = open(L + "it.json", "rb").read()
assert not raw.startswith(b"\xef\xbb\xbf")
print("CRLF only:", raw.count(b"\r\n") == raw.count(b"\n"))
it = json.loads(raw.decode("utf-8"))
en = json.loads(open(L + "en.json", "rb").read().decode("utf-8"))


def flat(o, p=()):
    if isinstance(o, dict):
        for k, v in o.items():
            yield from flat(v, p + (k,))
    else:
        yield ".".join(p), o


fe, fi = dict(flat(en)), dict(flat(it))
print("keys en", len(fe), "it", len(fi), "same keys:", list(fe) == list(fi))
ph = re.compile(r"\{\{[^}]*\}\}|<\d+/?>|</\d+>|<[a-zA-Z/][^>]*>")
bad = 0
same = []
for k in fe:
    a, b = sorted(ph.findall(fe[k])), sorted(ph.findall(fi[k]))
    if a != b:
        bad += 1
        print("PH", k, a, b)
    if not fi[k].strip():
        print("EMPTY", k)
    if fe[k].count("\n") != fi[k].count("\n"):
        print("NL", k)
    if fi[k] == fe[k] and len(fe[k]) > 3:
        same.append(k)
print("placeholder problems:", bad)
print("identical to English (%d):" % len(same))
for k in same:
    print("  ", k, "|", fe[k][:70])
# plural pairs
for k in fi:
    if k.endswith("_one") and k[:-4] + "_other" not in fi:
        print("one without other", k)
    if k.endswith("_other") and k[:-6] + "_one" not in fi:
        print("other without one", k)
