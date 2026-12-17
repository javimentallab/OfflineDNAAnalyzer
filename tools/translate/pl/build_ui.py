"""Join the translated chunks (ui_out_*.txt: index TAB translation) into ui/src/i18n/locales/pl.json.
Missing items are left in English (reported). Plural items carry four forms: one ||| few ||| many ||| other.
Usage: python -I -X utf8 tools/translate/pl/build_ui.py"""
import glob, json, os, re, sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
en = json.load(open(os.path.join(root, "ui/src/i18n/locales/en.json"), encoding="utf-8"))
items = json.load(open(os.path.join(here, "ui_items.json"), encoding="utf-8"))

tr = {}
for f in sorted(glob.glob(os.path.join(here, "ui_out_*.txt"))):
    for line in open(f, encoding="utf-8"):
        line = line.rstrip("\n").rstrip("\r")
        if not line:
            continue
        i, _, v = line.partition("\t")
        tr[int(i)] = v.replace("\\n", "\n")

by_path = {}
missing = 0
for idx, (path, kind, vals) in enumerate(items):
    t = tr.get(idx)
    if kind == "P":
        forms = t.split(" ||| ") if t is not None else None
        if forms is None or len(forms) != 4:
            if t is not None:
                print("bad plural", idx, file=sys.stderr)
            forms = None
        if forms is None:
            missing += 1
            forms = [vals[0], vals[0], vals[1], vals[1]]
        by_path[tuple(path)] = ("P", forms)
    else:
        if t is None or not t.strip():
            missing += 1
            t = vals[0]
        by_path[tuple(path)] = ("S", t)


NEW = []
EXTRA = json.load(open(os.path.join(here, "ui_new.json"), encoding="utf-8"))


def build(o, path):
    out = {}
    done = set()
    for k, v in o.items():
        if isinstance(v, dict):
            out[k] = build(v, path + (k,))
            continue
        m = re.match(r"^(.*)_(one|other)$", k)
        if m and path + (m.group(1),) in by_path and by_path[path + (m.group(1),)][0] == "P":
            b = m.group(1)
            if b in done:
                continue
            done.add(b)
            f = by_path[path + (b,)][1]
            for name, val in zip(("one", "few", "many", "other"), f):
                out[f"{b}_{name}"] = val
        elif path + (k,) in by_path:
            out[k] = by_path[path + (k,)][1]
        else:
            # key added to en.json after ui_items.json was made: left in English until translated
            key = "/".join(path + (k,))
            if key in EXTRA:
                out[k] = EXTRA[key]
            else:
                NEW.append(key)
                out[k] = v
    return out


pl = build(en, ())
text = json.dumps(pl, indent=2, ensure_ascii=False).replace("\n", "\r\n") + "\r\n"
dst = os.path.join(root, "ui/src/i18n/locales/pl.json")
with open(dst, "wb") as fh:
    fh.write(text.encode("utf-8"))
print("new keys in en.json not in the snapshot (English for now):", len(NEW), NEW[:3])
print(f"translated {len(tr)} of {len(items)} items, {missing} left in English -> {dst}")
