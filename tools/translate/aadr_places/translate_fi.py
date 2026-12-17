"""Finnish places of the AADR from the keys of ui/src/i18n/places/es.json (the English texts of the AADR).
Usage: python -I -X utf8 tools/translate/aadr_places/translate_fi.py
Same method as translate.py (parts between brackets/commas translated one by one, punctuation kept), with Finnish
grammar: the kind of place goes after the name joined with a hyphen («Tolna-piirikunta», «Grand Est -alue»)."""
import json, os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
d = os.path.join(here, "fi")

def table(name, cols=2):
    out = {}
    for line in open(os.path.join(d, name), encoding="utf-8"):
        line = line.rstrip("\n")
        if not line.strip() or line.startswith("#"): continue
        f = line.split("\t")
        if len(f) != cols: sys.exit(f"{name}: bad line {line!r}")
        out[tuple(f[:-1]) if cols > 2 else f[0]] = f[-1]
    return out
PARTS = table("parts.tsv"); NAMES = table("names.tsv"); COUNTRIES = table("countries.tsv"); KINDS = table("kinds.tsv", 3)
SUFFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "suffix"), key=lambda x: -len(x[0]))
PREFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "prefix"), key=lambda x: -len(x[0]))
KEEP = set(l.strip() for l in open(os.path.join(d, "keep.txt"), encoding="utf-8")) if os.path.exists(os.path.join(d, "keep.txt")) else set()
FLAGGED = []
ENGLISH = re.compile(r"\b(of|and|the|near|km|north|south|east|west|northern|southern|eastern|western|central|northeast|northwest|southeast|southwest|site|bank|basin|cemetery|village|cave|district|region|county|province|municipality|town|city|island|islands|river|lake|valley|bay|hills?|mountains?|coast|shore|area|part|field|farm|settlement|burial|grave|tomb|church|modern|left|right|upper|lower|greater|lesser|new|great|middle|steppe|forest|sea|mouth|from|between|close|border|interior|road|street|park|rock|shelter|necropolis|barrow|mound|quarry|hillfort|republic|krai|oblast|raion|department|arrondissement|prefecture|governorate|community|state|autonomous|parish|commune|reserve|desert|plain|peninsula|cape|mount|point|well|shaft|garden|station|house|hall|castle|abbey|kurgan|ancestors|born|migrants|in|on|at|or|for|to)\b", re.I)

def name(n):
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t: return t[n2]
    return n2
DIRS = {"north": "Pohjois-", "south": "Etelä-", "east": "Itä-", "west": "Länsi-", "northeast": "Koillis-", "northwest": "Luoteis-", "southeast": "Kaakkois-", "southwest": "Lounais-", "north-east": "Koillis-", "north-west": "Luoteis-", "south-east": "Kaakkois-", "south-west": "Lounais-", "central": "Keski-", "northern": "Pohjois-", "southern": "Etelä-", "eastern": "Itä-", "western": "Länsi-", "northeastern": "Koillis-", "northwestern": "Luoteis-", "southeastern": "Kaakkois-", "southwestern": "Lounais-"}
GO = {"north": "pohjoiseen", "south": "etelään", "east": "itään", "west": "länteen", "northeast": "koilliseen", "northwest": "luoteeseen", "southeast": "kaakkoon", "southwest": "lounaaseen", "north-east": "koilliseen", "north-west": "luoteeseen", "south-east": "kaakkoon", "south-west": "lounaaseen"}
DIR = "|".join(sorted(DIRS, key=len, reverse=True))
def known(x): return x in NAMES or x in COUNTRIES or kind(x) is not None
def fill(template, n):
    n0 = n
    n = part(n) if n not in NAMES and n not in COUNTRIES and kind(n) is not None else name(n)
    if n == n0 and ENGLISH.search(n): FLAGGED.append(n0)
    if " " in n.strip() and template.startswith("{n}-"): template = "{n} -" + template[4:]
    return template.replace("{n}", n)
def kind(s):
    m = re.match(r"^(.*?)(\s+(?:\d+[a-z]?|[IVX]+|[A-Z]))?$", s)
    for core, num in ((s, ""), (m.group(1), m.group(2) or "")) if m and m.group(2) else ((s, ""),):
        for en, tr in SUFFIX:
            for sep in (" ", "-"):
                if core.endswith(sep + en) and len(core) > len(en) + 1 and (sep == " " or en[0].isupper() or en in HYPHEN_LOWER):
                    n = core[: -len(en) - 1].strip()
                    if n.endswith("'s") or n.endswith("’s"): n = n[:-2]
                    return fill(tr, n) + num
        for en, tr in PREFIX:
            if core.startswith(en + " ") and len(core) > len(en) + 1:
                return fill(tr, core[len(en) + 1 :]) + num
    return None
HYPHEN_LOWER = {"cave", "hillfort", "cemetery"}
def part(s):
    if s in PARTS: return PARTS[s]
    if s in NAMES or s in COUNTRIES: return name(s)
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m: return f"{m.group(1)} km {GO[m.group(2).lower()]} kohteesta {part(m.group(3))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m: return f"lähellä kohdetta {part(m.group(1))}"
    k = kind(s)
    if k is not None: return k
    m = re.match(rf"^(?:({DIR})\s+(?:part\s+)?of|({DIR}))\s+(.+)$", s, re.I)
    if m and known(m.group(3)):
        return DIRS[(m.group(1) or m.group(2)).lower()] + part(m.group(3))
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m: return f"{m.group(1)} km {GO[m.group(2).lower()]} kohteesta {part(m.group(3))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m: return f"lähellä kohdetta {part(m.group(1))}"
    if ENGLISH.search(s): FLAGGED.append(s)
    return s
def translate(text):
    pieces = re.split(r"([(),/])", text)
    out = []
    for p in pieces:
        if p in "(),/" or not p.strip(): out.append(p); continue
        lead = p[: len(p) - len(p.lstrip())]; trail = p[len(p.rstrip()) :]
        out.append(lead + part(p.strip()) + trail)
    t = "".join(out)
    if t != text and t[:1].islower() and text[:1].isupper(): t = t[0].upper() + t[1:]
    return t
def split(t):
    m = re.match(r"^(.+?)\s*\(([^()]*)\)\s*$", t.strip().strip('"').strip())
    return len(m.group(2).split(",")) if m else None
es = json.load(open(os.path.join(root, "ui/src/i18n/places/es.json"), encoding="utf-8"))
out = {}; left = {}; shape = []
for loc in es:
    FLAGGED.clear()
    # texts with brackets inside brackets: keep as the AADR writes them except plain parts (translate part by part anyway)
    t = translate(loc)
    if split(t) != split(loc): shape.append(f"{loc} -> {t}")
    out[loc] = t
    for p in FLAGGED:
        if p not in KEEP: left.setdefault(p, []).append(loc)
dest = os.path.join(root, "ui", "src", "i18n", "places", "fi.json")
with open(dest, "w", encoding="utf-8", newline="\n") as f:
    json.dump(out, f, ensure_ascii=False, indent=0); f.write("\n")
with open(os.path.join(here, "left_fi.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])): f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
print(len(out), "left", len(left), "shape", len(shape), shape[:5])
