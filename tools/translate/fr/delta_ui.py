"""Find the keys of en.json that are new or changed since ui_in_*.txt was cut; write them to ui_delta_in.txt as 'key|text'."""
import json, os, glob, re
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
en = json.load(open(os.path.join(root, "ui/src/i18n/locales/en.json"), encoding="utf-8"))
todo = json.load(open(os.path.join(here, "todo_keys.json")))
auto = json.load(open(os.path.join(here, "auto.json"), encoding="utf-8"))
old = {}
for f in sorted(glob.glob(os.path.join(here, "ui_in_*.txt"))):
    for line in open(f, encoding="utf-8", newline="").read().split("\n"):
        line = line.rstrip("\r")
        if line:
            i, _, t = line.partition("|")
            old[todo[int(i)]] = t.replace("\\n", "\n")
def walk(x, p=()):
    if isinstance(x, dict):
        for k, v in x.items():
            yield from walk(v, p + (k,))
    else:
        yield ".".join(p), x
cur = dict(walk(en))
delta = []
for k, v in cur.items():
    if k in old and old[k] != v:
        delta.append((k, v, "changed"))
    elif k not in old and auto.get(k) != v:
        delta.append((k, v, "new"))
gone = [k for k in list(old) + list(auto) if k not in cur]
open(os.path.join(here, "ui_delta_in.txt"), "w", encoding="utf-8", newline="\n").write(
    "".join(f"{k}|{v.replace(chr(10), chr(92) + 'n')}\n" for k, v, _ in delta))
print(len(delta), [d[0] + ":" + d[2] for d in delta][:40], "gone", gone[:10])
