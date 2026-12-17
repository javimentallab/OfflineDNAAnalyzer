"""Korean places of the AADR (ui/src/i18n/places/ko.json), adapted from translate.py (es): same
parts logic, Korean templates, keys taken from ui/src/i18n/places/es.json (no database needed).
Usage: python -I -X utf8 tools/translate/aadr_places/de/translate_ko.py"""
import json, os, re, sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", "..", ".."))


def table(name, cols=2):
    out = {}
    path = os.path.join(here, name)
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
KEEP = {l.strip() for l in open(os.path.join(here, "keep.txt"), encoding="utf-8") if l.strip() and not l.startswith("#")}
KOMITAT = table("komitat.txt")
SUFFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "suffix"), key=lambda x: -len(x[0]))
PREFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "prefix"), key=lambda x: -len(x[0]))


def name(n):
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t:
            return t[n2]
    return n2


DIRS = {"north": "북", "south": "남", "east": "동", "west": "서", "northeast": "북동", "northwest": "북서",
        "southeast": "남동", "southwest": "남서", "north-east": "북동", "north-west": "북서", "south-east": "남동",
        "south-west": "남서", "central": "중", "northern": "북", "southern": "남", "eastern": "동", "western": "서",
        "northeastern": "북동", "northwestern": "북서", "southeastern": "남동", "southwestern": "남서"}
ADV = DIRS
DIR = "|".join(sorted(DIRS, key=len, reverse=True))


def known(x):
    return x in NAMES or x in COUNTRIES or x in PARTS or kind(x) is not None


def fill(template, n):
    n0 = n
    n = part(n) if n in PARTS or (n not in NAMES and n not in COUNTRIES and kind(n) is not None) else name(n)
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
                    if en == "County" and n in KOMITAT:
                        g = KOMITAT[n]
                        if False:
                            return s
                        tr = "{n}" + g
                    return fill(tr, n) + num
        for en, tr in PREFIX:
            if core.startswith(en + " ") and len(core) > len(en) + 1:
                return fill(tr, core[len(en) + 1 :]) + num
    return None


HYPHEN_LOWER = {"cave", "hillfort", "cemetery"}


def part(s):
    if s in PARTS:
        r = PARTS[s]
        return r
    if s in NAMES or s in COUNTRIES:
        return name(s)
    k = kind(s)
    if k is not None:
        return k
    m = re.match(rf"^(?:({DIR})\s+part\s+of|({DIR})\s+of)\s+(.+)$", s, re.I)
    if m and known(m.group(3)):
        return f"{part(m.group(3))} {DIRS[(m.group(1) or m.group(2)).lower()]}부"
    m = re.match(rf"^({DIR})\s+(.+)$", s, re.I)
    if m and known(m.group(2)):
        return f"{part(m.group(2))} {DIRS[m.group(1).lower()]}부"
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m:
        return f"{part(m.group(3))} {DIRS[m.group(2).lower()]}쪽 {m.group(1)} km"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return f"{part(m.group(1))} 인근"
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
        trail = p[len(p.rstrip()) :]
        out.append(lead + part(p.strip()) + trail)
    t = "".join(out)
    return t


FLAGGED = []
ENGLISH = re.compile(r"\b(of|and|the|near|km|north|south|east|west|northern|southern|eastern|western|central|northeast|northwest|southeast|southwest|"
                     r"site|bank|basin|cemetery|village|cave|district|region|county|province|municipality|town|city|island|islands|river|lake|"
                     r"valley|bay|hills?|mountains?|coast|shore|area|part|field|farm|settlement|burial|grave|tomb|church|modern|left|right|upper|"
                     r"lower|greater|lesser|new|great|middle|steppe|forest|sea|mouth|from|between|close|border|interior|road|street|park|"
                     r"rock|shelter|necropolis|barrow|mound|quarry|hillfort|republic|krai|oblast|raion|department|arrondissement|"
                     r"prefecture|governorate|community|state|autonomous|parish|commune|reserve|desert|plain|peninsula|cape|"
                     r"mount|point|well|shaft|garden|station|house|hall|castle|abbey|kurgan|ancestors|born|migrants|in|on|at|or|for|to)\b", re.I)


def split(t):
    m = re.match(r"^(.+?)\s*\(([^()]*)\)\s*$", t.strip().strip('"').strip())
    return len(m.group(2).split(",")) if m else None


keys = list(json.load(open(os.path.join(root, "ui", "src", "i18n", "places", "es.json"), encoding="utf-8")).keys())
out = {}
left = {}
shape = []
for loc in keys:
    FLAGGED.clear()
    t = translate(loc)
    if split(t) != split(loc):
        shape.append(f"{loc} -> {t}")
    out[loc] = t
    if loc not in WHOLE:
        for p in FLAGGED:
            if p not in KEEP:
                left.setdefault(p, []).append(loc)
json.dump(out, open(os.path.join(here, "auto_ko.json"), "w", encoding="utf-8", newline="\n"), ensure_ascii=False, indent=0)
with open(os.path.join(here, "left_ko.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
        f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
with open(os.path.join(here, "shape_ko.local.txt"), "w", encoding="utf-8", newline="\n") as f:
    f.write("\n".join(shape))
print(len(out), "left parts:", len(left), "shape:", len(shape))
