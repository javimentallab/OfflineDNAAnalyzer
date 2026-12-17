"""Hebrew places of the AADR (ui/src/i18n/places/he.json), adapted from aadr_places/translate_fi.py: each part between
brackets/commas is translated on its own (hand tables in this folder: parts, names, countries, kinds, whole), the
punctuation stays where the AADR puts it. Generic word first («מחוז X», «מערת X»); little-known site names stay in Latin.
Usage: python -I -X utf8 tools/translate/he/places/translate_he.py
Writes ui/src/i18n/places/he.json and left_he.local.tsv (parts with English words still in them)."""
import json, os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", "..", ".."))
d = here


def table(name, cols=2):
    out = {}
    for line in open(os.path.join(d, name), encoding="utf-8"):
        line = line.rstrip("\n")
        if not line.strip() or line.startswith("#"):
            continue
        f = line.split("\t")
        if len(f) != cols:
            sys.exit(f"{name}: bad line {line!r}")
        out[tuple(f[:-1]) if cols > 2 else f[0]] = f[-1]
    return out


PARTS = table("parts.tsv"); NAMES = table("names.tsv"); COUNTRIES = table("countries.tsv"); KINDS = table("kinds.tsv", 3)
WHOLE = table("whole.tsv")
SUFFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "suffix"), key=lambda x: -len(x[0]))
PREFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "prefix"), key=lambda x: -len(x[0]))
KEEP = {l.strip() for l in open(os.path.join(d, "keep.txt"), encoding="utf-8") if l.strip() and not l.startswith("#")}
FLAGGED = []
ENGLISH = re.compile(r"\b(of|and|the|near|km|north|south|east|west|northern|southern|eastern|western|central|northeast|northwest|southeast|southwest|site|bank|basin|cemetery|village|cave|district|region|county|province|municipality|town|city|island|islands|river|lake|valley|bay|hills?|mountains?|coast|shore|area|part|field|farm|settlement|burial|grave|tomb|church|modern|left|right|upper|lower|greater|lesser|new|great|middle|steppe|forest|sea|mouth|from|between|close|border|interior|road|street|park|rock|shelter|necropolis|barrow|mound|quarry|hillfort|republic|krai|oblast|raion|department|arrondissement|prefecture|governorate|community|state|autonomous|parish|commune|reserve|desert|plain|peninsula|cape|mount|point|well|shaft|garden|station|house|hall|castle|abbey|kurgan|ancestors|born|migrants|in|on|at|or|for|to)\b", re.I)
HEB = re.compile(r"[֐-׿]")


def name(n):
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t:
            return t[n2]
    return n2


DIRS = {"north": "צפון", "south": "דרום", "east": "מזרח", "west": "מערב", "northeast": "צפון-מזרח", "northwest": "צפון-מערב", "southeast": "דרום-מזרח", "southwest": "דרום-מערב", "north-east": "צפון-מזרח", "north-west": "צפון-מערב", "south-east": "דרום-מזרח", "south-west": "דרום-מערב", "central": "מרכז", "northern": "צפון", "southern": "דרום", "eastern": "מזרח", "western": "מערב", "northeastern": "צפון-מזרח", "northwestern": "צפון-מערב", "southeastern": "דרום-מזרח", "southwestern": "דרום-מערב"}
FEM = {"north": "צפונית", "south": "דרומית", "east": "מזרחית", "west": "מערבית", "northeast": "צפון-מזרחית", "northwest": "צפון-מערבית", "southeast": "דרום-מזרחית", "southwest": "דרום-מערבית", "north-east": "צפון-מזרחית", "north-west": "צפון-מערבית", "south-east": "דרום-מזרחית", "south-west": "דרום-מערבית"}
DIR = "|".join(sorted(DIRS, key=len, reverse=True))


def lam(x):
    return "ל" + x if HEB.match(x[:1]) else "ל-" + x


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
    if m and known(m.group(3)):
        return DIRS[(m.group(1) or m.group(2)).lower()] + " " + part(m.group(3))
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m and m.group(2).lower() in FEM:
        return f"{m.group(1)} ק\"מ {FEM[m.group(2).lower()]} {lam(part(m.group(3)))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return f"ליד {part(m.group(1))}"
    if ENGLISH.search(s):
        FLAGGED.append(s)
    return s


def translate(text):
    if text in WHOLE:
        return WHOLE[text]
    pieces = re.split(r"([(),/])", text)
    out = []
    for p in pieces:
        if p in "(),/" or not p.strip():
            out.append(p)
            continue
        lead = p[: len(p) - len(p.lstrip())]
        trail = p[len(p.rstrip()):]
        out.append(lead + part(p.strip()) + trail)
    return "".join(out)


def split(t):
    m = re.match(r"^(.+?)\s*\(([^()]*)\)\s*$", t.strip().strip('"').strip())
    return len(m.group(2).split(",")) if m else None


if __name__ == "__main__":
    es = json.load(open(os.path.join(root, "ui", "src", "i18n", "places", "es.json"), encoding="utf-8"))
    out = {}; left = {}; shape = []
    for loc in es:
        FLAGGED.clear()
        t = translate(loc)
        if split(t) != split(loc):
            shape.append(f"{loc} -> {t}")
        out[loc] = t
        for p in FLAGGED:
            if p not in KEEP:
                left.setdefault(p, []).append(loc)
    dest = os.path.join(root, "ui", "src", "i18n", "places", "he.json")
    with open(dest, "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, ensure_ascii=False, indent=0)
        f.write("\n")
    with open(os.path.join(here, "left_he.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
        for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
            f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
    with open(os.path.join(here, "shape_he.local.txt"), "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(shape))
    print(len(out), "left", len(left), "shape", len(shape), shape[:5])
