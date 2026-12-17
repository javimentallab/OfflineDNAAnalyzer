"""Danish version of tools/translate/aadr_places/translate.py, without the AADR database: the places
come from the keys of ui/src/i18n/places/es.json (the exact English texts of the AADR).

Usage: python -I -X utf8 tools/translate/da/translate_places.py
Tables in tools/translate/da/aadr/: parts.tsv, names.tsv, countries.tsv, kinds.tsv, whole.tsv, keep.txt.
"""
import json
import os
import re
import sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
d = os.path.join(here, "aadr")


def table(name, cols=2):
    out = {}
    path = os.path.join(d, name)
    if not os.path.exists(path):
        return out
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if not line.strip() or line.startswith("#"):
            continue
        f = line.split("\t")
        if len(f) != cols:
            sys.exit(f"{name}: bad line {line!r}")
        out[tuple(f[:-1]) if cols > 2 else f[0]] = f[-1]
    return out


PARTS = table("parts.tsv")
NAMES = table("names.tsv")
COUNTRIES = table("countries.tsv")
WHOLE = table("whole.tsv")
KINDS = table("kinds.tsv", 3)
KEEP = set()
if os.path.exists(os.path.join(d, "keep.txt")):
    KEEP = {l.strip() for l in open(os.path.join(d, "keep.txt"), encoding="utf-8") if l.strip() and not l.startswith("#")}
SUFFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "suffix"), key=lambda x: -len(x[0]))
PREFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "prefix"), key=lambda x: -len(x[0]))


def name(n):
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t:
            return t[n2]
    return n2


# direction word as a prefix of a name (compound: Nordkina) or adjective (det nordlige X)
DIRS = {"north": "nord", "south": "syd", "east": "øst", "west": "vest", "northeast": "nordøst", "northwest": "nordvest",
        "southeast": "sydøst", "southwest": "sydvest", "north-east": "nordøst", "north-west": "nordvest", "south-east": "sydøst",
        "south-west": "sydvest", "central": "central", "northern": "nord", "southern": "syd", "eastern": "øst", "western": "vest",
        "northeastern": "nordøst", "northwestern": "nordvest", "southeastern": "sydøst", "southwestern": "sydvest", "middle": "midt",
        "upper": "øvre", "lower": "nedre"}
ADJ = {"nord": "nordlige", "syd": "sydlige", "øst": "østlige", "vest": "vestlige", "nordøst": "nordøstlige", "nordvest": "nordvestlige",
       "sydøst": "sydøstlige", "sydvest": "sydvestlige", "central": "centrale", "midt": "midterste"}
DIR = "|".join(sorted(DIRS, key=len, reverse=True))


def dirname(dr, x):
    """«norte de China» → «Nordkina»; with several words, «det nordlige Nordamerika»-style."""
    if " " not in x and "-" not in x and x[:1].isupper():
        return dr.capitalize() + x[0].lower() + x[1:] if dr not in ("øvre", "nedre") else dr.capitalize() + " " + x
    return f"det {ADJ.get(dr, dr)} {x}" if dr in ADJ else f"{dr} {x}"


def known(x):
    return x in NAMES or x in COUNTRIES or kind(x) is not None


def fill(template, n):
    n0 = n
    n = part(n) if n not in NAMES and n not in COUNTRIES and kind(n) is not None else name(n)
    if n == n0 and ENGLISH.search(n):
        FLAGGED.append(n0)
    return template.replace("{n}", n)


def kind(s):
    m = re.match(r"^(.*?)(\s+(?:\d+[a-z]?|[IVX]+|[A-Z]))?$", s)
    for core, num in ((s, ""), (m.group(1), m.group(2) or "")) if m and m.group(2) else ((s, ""),):
        for en, tr in SUFFIX:
            for sep in (" ", "-"):
                if core.endswith(sep + en) and len(core) > len(en) + 1 and (sep == " " or en[0].isupper() or en in HYPHEN_LOWER):
                    n = core[: -len(en) - 1].strip()
                    if n.endswith("'s") or n.endswith("’s"):
                        n = n[:-2]
                    return fill(tr, n) + num
        for en, tr in PREFIX:
            if core.startswith(en + " ") and len(core) > len(en) + 1:
                return fill(tr, core[len(en) + 1:]) + num
    return None


HYPHEN_LOWER = {"cave", "hillfort", "cemetery"}


def part(s):
    if s in PARTS:
        return PARTS[s]
    if s in NAMES or s in COUNTRIES:
        return name(s)
    k = kind(s)
    if k is not None:
        return k
    m = re.match(rf"^(?:({DIR})\s+(?:part\s+)?of|({DIR}))\s+(.+)$", s, re.I)
    if m:
        rest = m.group(3)
        if known(rest):
            d_ = DIRS[(m.group(1) or m.group(2)).lower()]
            return dirname(d_, part(rest))
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m:
        return f"{m.group(1)} km {DIRS[m.group(2).lower()]} for {part(m.group(3))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return f"nær {part(m.group(1))}"
    if ENGLISH.search(s):
        FLAGGED.append(s)
    return s


def translate(text):
    if text in WHOLE:
        return WHOLE[text]
    pieces = re.split(r"([(),/])", text)
    out = []
    for p in pieces:
        if p in "(),/":
            out.append(p)
            continue
        if not p.strip():
            out.append(p)
            continue
        lead = p[: len(p) - len(p.lstrip())]
        trail = p[len(p.rstrip()):]
        core = p.strip()
        out.append(lead + (part(core) if core else "") + trail)
    t = "".join(out)
    if t != text and t[:1].islower() and text[:1].isupper():
        t = t[0].upper() + t[1:]
    return t


FLAGGED = []
ENGLISH = re.compile(r"\b(of|and|the|near|km|north|south|east|west|northern|southern|eastern|western|central|northeast|northwest|southeast|southwest|"
                     r"site|bank|basin|cemetery|village|cave|district|region|county|province|municipality|town|city|island|islands|river|lake|"
                     r"valley|bay|hills?|mountains?|coast|shore|area|part|field|farm|settlement|burial|grave|tomb|church|modern|left|right|upper|"
                     r"lower|greater|lesser|new|great|middle|steppe|forest|sea|mouth|from|between|close|border|interior|road|street|park|"
                     r"rock|shelter|cemetery|necropolis|barrow|mound|quarry|hillfort|republic|krai|oblast|raion|department|arrondissement|"
                     r"prefecture|governorate|community|state|autonomous|parish|commune|island|reserve|valley|desert|plain|peninsula|cape|"
                     r"mount|point|well|shaft|garden|station|house|hall|castle|abbey|kurgan|ancestors|born|migrants|in|on|at|or|for|to)\b", re.I)


def split(t):
    m = re.match(r"^(.+?)\s*\(([^()]*)\)\s*$", t.strip().strip('"').strip())
    return len(m.group(2).split(",")) if m else None


es = json.load(open(os.path.join(root, "ui", "src", "i18n", "places", "es.json"), encoding="utf-8"))
rows = list(es.keys())
out = {}
left = {}
shape = []
for loc in rows:
    FLAGGED.clear()
    t = translate(loc)
    if split(t) != split(loc):
        shape.append(f"{loc} -> {t}")
    out[loc] = t
    if loc not in WHOLE:
        for p in FLAGGED:
            if p not in KEEP:
                left.setdefault(p, []).append(loc)

dest = os.path.join(root, "ui", "src", "i18n", "places", "da.json")
with open(dest, "w", encoding="utf-8", newline="\n") as f:
    json.dump({k: out[k] for k in rows}, f, ensure_ascii=False, indent=0)
    f.write("\n")
with open(os.path.join(here, "aadr", "left.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
        f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
with open(os.path.join(here, "aadr", "changed.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for k in rows:
        f.write(f"{k}\t{out[k]}\n")
print(f"{len(rows)} places, {sum(1 for k in rows if out[k] != k)} change -> {os.path.relpath(dest, root)}")
print(f"parts with English left: {len(left)}")
print(f"split differently: {len(shape)} {shape[:10]}")
