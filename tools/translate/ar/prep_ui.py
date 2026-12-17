"""Cut en.json into chunks 'id|text' (newline = two chars \n). Plural groups (_one+_other) are emitted as P<n>.one / P<n>.other
and must be answered with P<n>.zero/one/two/few/many/other."""
import json, re, os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
en = json.load(open(os.path.join(root, "ui/src/i18n/locales/en.json"), encoding="utf-8"))
es = json.load(open(os.path.join(root, "ui/src/i18n/locales/es.json"), encoding="utf-8"))
def walk(x, p=()):
    if isinstance(x, dict):
        for k, v in x.items():
            yield from walk(v, p + (k,))
    else:
        yield p, x
flat = [(".".join(p), v) for p, v in walk(en)]
fd = dict(flat)
esf = {".".join(p): v for p, v in walk(es)}
groups = {}  # base -> n
for k, v in flat:
    if k.endswith("_one") and k[:-4] + "_other" in fd:
        groups[k[:-4]] = len(groups)
plural_keys = {}
for b, n in groups.items():
    plural_keys[b + "_one"] = (n, "one"); plural_keys[b + "_other"] = (n, "other")
auto, todo = {}, []   # todo: (id, text)
mapping = []          # ordered ids
for k, v in flat:
    stripped = re.sub(r"\{\{[^}]*\}\}|<[^>]*>", "", v)
    if k in plural_keys:
        n, f = plural_keys[k]
        todo.append((f"P{n}.{f}", v)); continue
    if not re.search(r"[A-Za-z]{2}", stripped) or esf.get(k) == v:
        auto[k] = v
    else:
        todo.append((k, v))
json.dump(auto, open(os.path.join(here, "auto.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=0)
json.dump(groups, open(os.path.join(here, "groups.json"), "w", encoding="utf-8"))
json.dump([k for k, _ in todo], open(os.path.join(here, "todo_keys.json"), "w", encoding="utf-8"))
chunks, cur, size = [], [], 0
for i, (k, v) in enumerate(todo):
    line = f"{i}|" + v.replace("\n", "\n")
    if k.startswith("P"): line = f"{k}|" + v.replace("\n", "\n")
    else: line = f"{i}|" + v.replace("\n", "\n")
    if size + len(line) > 24000 and cur:
        chunks.append(cur); cur, size = [], 0
    cur.append(line); size += len(line) + 1
chunks.append(cur)
for n, c in enumerate(chunks):
    open(os.path.join(here, f"ui_in_{n:02d}.txt"), "w", encoding="utf-8", newline="\n").write("\n".join(c) + "\n")
print(len(flat), len(auto), len(todo), len(chunks), len(groups))
