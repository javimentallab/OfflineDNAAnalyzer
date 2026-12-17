import json, re, collections, os, sys
root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
d = json.load(open(os.path.join(root, "ui/src/i18n/places/es.json"), encoding="utf-8"))
c = collections.Counter()
for k in d:
    for p in re.split(r"[(),/]", k):
        p = p.strip()
        if p:
            c[p] += 1
pat = re.compile(sys.argv[1])
print(sorted(p for p in c if pat.search(p)))
