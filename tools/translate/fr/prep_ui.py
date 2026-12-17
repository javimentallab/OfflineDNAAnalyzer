"""Split en.json into chunks of lines 'id|text' (newline written as the two characters \\n) to translate by hand.
Values with nothing to translate (or equal in es.json to en.json: brand names) are kept automatically."""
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

flat = list(walk(en))
esf = dict(walk(es))
todo, auto = [], {}
for k, v in flat:
    stripped = re.sub(r"\{\{[^}]*\}\}|<[^>]*>", "", v)
    if not re.search(r"[A-Za-z]{2}", stripped) or esf.get(k) == v:
        auto[".".join(k)] = v
    else:
        todo.append((".".join(k), v))
json.dump(auto, open(os.path.join(here, "auto.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=0)
json.dump([k for k, _ in todo], open(os.path.join(here, "todo_keys.json"), "w", encoding="utf-8"))
chunks, cur, size = [], [], 0
for i, (k, v) in enumerate(todo):
    line = f"{i}|" + v.replace("\n", "\\n")
    if size + len(line) > 20000 and cur:
        chunks.append(cur); cur, size = [], 0
    cur.append(line); size += len(line) + 1
chunks.append(cur)
for n, c in enumerate(chunks):
    open(os.path.join(here, f"ui_in_{n:02d}.txt"), "w", encoding="utf-8", newline="\n").write("\n".join(c) + "\n")
print(len(flat), len(auto), len(todo), len(chunks))
