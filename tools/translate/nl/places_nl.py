"""Dutch version of tools/translate/aadr_places/translate.py: the places of the AADR into Dutch
(ui/src/i18n/places/nl.json, keyed by the exact English text of the AADR).

Usage: python -I -X utf8 places_nl.py <sqlite with table sample(locality)> <out.json>

Same method as the Spanish one: each part between brackets and commas is translated on its own and
the punctuation stays where it is. Tables are in pl_tables/ (parts, names, countries, kinds, whole,
keep). Dutch has no articles, so a kind of place is just `kind name` or `kind van name`.
"""
import json
import os
import re
import sqlite3
import sys

db, dest = sys.argv[1], sys.argv[2]
here = os.path.dirname(os.path.abspath(__file__))
d = os.path.join(here, "pl_tables")


def table(name, cols=2):
    out = {}
    path = os.path.join(d, name)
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
KEEP = {l.strip() for l in open(os.path.join(d, "keep.txt"), encoding="utf-8") if l.strip() and not l.startswith("#")}
SUFFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "suffix"), key=lambda x: -len(x[0]))
PREFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "prefix"), key=lambda x: -len(x[0]))


def of(x):
    return "van " + x


def name(n):
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t:
            return t[n2]
    return n2


DIRS = {"north": "noorden", "south": "zuiden", "east": "oosten", "west": "westen", "northeast": "noordoosten",
        "northwest": "noordwesten", "southeast": "zuidoosten", "southwest": "zuidwesten", "north-east": "noordoosten",
        "north-west": "noordwesten", "south-east": "zuidoosten", "south-west": "zuidwesten", "central": "midden",
        "northern": "noorden", "southern": "zuiden", "eastern": "oosten", "western": "westen", "northeastern": "noordoosten",
        "northwestern": "noordwesten", "southeastern": "zuidoosten", "southwestern": "zuidwesten"}
DIR = "|".join(sorted(DIRS, key=len, reverse=True))
# the direction as it is said before an area name: «Northern China» → «Noord-China»
DIRPRE = {"noorden": "Noord", "zuiden": "Zuid", "oosten": "Oost", "westen": "West", "noordoosten": "Noordoost",
          "noordwesten": "Noordwest", "zuidoosten": "Zuidoost", "zuidwesten": "Zuidwest", "midden": "Midden"}
DIRTEN = {"noorden": "ten noorden", "zuiden": "ten zuiden", "oosten": "ten oosten", "westen": "ten westen",
          "noordoosten": "ten noordoosten", "noordwesten": "ten noordwesten", "zuidoosten": "ten zuidoosten",
          "zuidwesten": "ten zuidwesten", "midden": "in het midden"}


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
                return fill(tr, core[len(en) + 1 :]) + num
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
            if m.group(1):
                return f"{d_} {of(part(rest))}"
            # «Northern China» → «Noord-China»
            r = part(rest)
            return f"{DIRPRE[d_]}-{r}"
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m:
        return f"{m.group(1)} km {DIRTEN[DIRS[m.group(2).lower()]]} {of(part(m.group(3)))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return f"bij {part(m.group(1))}"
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
        trail = p[len(p.rstrip()) :]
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


con = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
rows = con.execute("SELECT DISTINCT locality FROM sample").fetchall()
out = {}
left = {}
shape = []
for (loc,) in rows:
    FLAGGED.clear()
    t = translate(loc)
    if split(t) != split(loc):
        shape.append(f"{loc} -> {t}")
    if t != loc:
        out[loc] = t
    if loc not in WHOLE:
        for p in FLAGGED:
            if p not in KEEP:
                left.setdefault(p, []).append(loc)

with open(dest, "w", encoding="utf-8", newline="\n") as f:
    json.dump(dict(sorted(out.items())), f, ensure_ascii=False, indent=0)
    f.write("\n")
with open(os.path.join(here, "places_left_nl.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
        f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
with open(os.path.join(here, "places_shape_nl.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(shape) + "\n")
print(f"{len(out)} of {len(rows)} places change -> {dest}")
print(f"parts with English left: {len(left)}")
print(f"split differently: {len(shape)} {shape[:5]}")
