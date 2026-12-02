"""Translate the places of the AADR (the `locality` of each person) into one language, for the
interface (ui/src/i18n/places/<lang>.json, keyed by the exact English text of the AADR).

Usage: python -I -X utf8 tools/translate/aadr_places/translate.py es <aadr samples.sqlite>

The AADR writes «site (region, district, …)». Each part between brackets and commas is
translated on its own and the punctuation stays where it is, so the interface splits the
translation as it splits the English. A part is, by order:
  1. a line of <lang>/parts.tsv (English part, translation), written by hand;
  2. a name of <lang>/names.tsv or <lang>/countries.tsv (exonyms: England → Inglaterra);
  3. a kind of place from <lang>/kinds.tsv (Hajdú-Bihar County → condado de Hajdú-Bihar);
  4. a cardinal point before a country or a known name (Northern China → norte de China), or a
     distance from a place (4 km southeast of X → a 4 km al sudeste de X), near a place;
  5. otherwise, the part as it comes (proper names: Berettyóújfalu).
A whole text in <lang>/whole.tsv (English, translation) replaces all this: the texts whose
brackets the AADR does not close or nests. A standalone «unknown» stays in English: the
interface leaves it out. Only the texts that change are written.

Lists what is left with English words (<lang>/keep.txt: parts that are right as they are) and
the texts whose translation would split differently from the English; writes every change and
what is left to changed_<lang>.local.tsv and left_<lang>.local.tsv, to review them.
"""
import json
import os
import re
import sqlite3
import sys

lang, db = sys.argv[1], sys.argv[2]
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
d = os.path.join(here, lang)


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

FEMININE = {"región", "provincia", "ciudad", "isla", "islas", "costa", "cuenca", "comuna", "parroquia", "cueva", "cuevas", "bahía",
            "colina", "colinas", "península", "llanura", "meseta", "caverna", "necrópolis", "cantera", "tumba", "granja", "iglesia",
            "abadía", "estepa", "orilla", "unidad", "prefectura", "gobernación", "República", "Comunidad", "Región", "reserva", "orilla"}
MASCULINE = {"distrito", "condado", "municipio", "óblast", "krai", "raión", "departamento", "pueblo", "río", "lago", "valle", "monte",
             "montes", "desierto", "yacimiento", "cementerio", "estado", "asentamiento", "castro", "embalse", "parque", "túmulo",
             "kurgán", "castillo", "monasterio", "fuerte", "abrigo", "conchero", "ulus", "golfo", "estrecho", "cabo", "palacio",
             "campo", "mar", "delta", "bajo"}


def of(x):
    """«de» before a translated place: «del pueblo de X», «de la ciudad de X», «de X»."""
    w = x.split(" ", 1)[0]
    plural = w.endswith("s") and w not in {"montes"} and w in FEMININE | MASCULINE and w not in {"necrópolis", "ulus", "islas"}
    if w in FEMININE:
        return ("de las " if w in {"islas", "colinas", "cuevas"} else "de la ") + x
    if w in MASCULINE:
        return ("de los " if w == "montes" else "del ") + x
    return "de " + x


def name(n):
    """A proper name in the language when it has an established one."""
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t:
            return t[n2]
    return n2


DIRS = {"north": "norte", "south": "sur", "east": "este", "west": "oeste", "northeast": "nordeste", "northwest": "noroeste",
        "southeast": "sudeste", "southwest": "sudoeste", "north-east": "nordeste", "north-west": "noroeste", "south-east": "sudeste",
        "south-west": "sudoeste", "central": "centro", "northern": "norte", "southern": "sur", "eastern": "este", "western": "oeste",
        "northeastern": "nordeste", "northwestern": "noroeste", "southeastern": "sudeste", "southwestern": "sudoeste"}
DIR = "|".join(sorted(DIRS, key=len, reverse=True))


def known(x):
    """Whether a part is a known name or a kind of place (so a cardinal point before it is a
    direction and not part of a proper name such as «North Uist»)."""
    return x in NAMES or x in COUNTRIES or kind(x) is not None


def fill(template, n):
    """A kind of place with its name; «de» takes the article of a place said with its kind
    («valle del río Don»)."""
    n0 = n
    n = part(n) if n not in NAMES and n not in COUNTRIES and kind(n) is not None else name(n)
    if n == n0 and ENGLISH.search(n):
        FLAGGED.append(n0)
    return template.replace("de {n}", of(n)) if "de {n}" in template else template.replace("{n}", n)


def kind(s):
    # A number or a letter after the kind: «X Cave 2», «X Cave II».
    m = re.match(r"^(.*?)(\s+(?:\d+[a-z]?|[IVX]+|[A-Z]))?$", s)
    for core, num in ((s, ""), (m.group(1), m.group(2) or "")) if m and m.group(2) else ((s, ""),):
        for en, tr in SUFFIX:
            # «Denisova-Cave», «Kherlen-River»: the kind joined with a hyphen.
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
    """One part between brackets and commas, without the spaces around it."""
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
            return f"{d_} {of(part(rest))}"
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m:
        return f"a {m.group(1)} km al {DIRS[m.group(2).lower()]} {of(part(m.group(3)))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return f"cerca {of(part(m.group(1)))}"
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
    """How many parts the interface shows between the brackets, as aadrPlace
    (ui/src/lib/aadrText.ts) splits them: the same for the translation as for the English, so
    the country (the last part) is left out of both."""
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

dest = os.path.join(root, "ui", "src", "i18n", "places", f"{lang}.json")
os.makedirs(os.path.dirname(dest), exist_ok=True)
with open(dest, "w", encoding="utf-8", newline="\n") as f:
    json.dump(dict(sorted(out.items())), f, ensure_ascii=False, indent=0)
    f.write("\n")
# For the review, not kept in the repository (*.local.*).
with open(os.path.join(here, f"changed_{lang}.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for k, v in sorted(out.items()):
        f.write(f"{k}\t{v}\n")
with open(os.path.join(here, f"left_{lang}.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
        f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
print(f"{lang}: {len(out)} of {len(rows)} places change -> {os.path.relpath(dest, root)}")
print(f"parts with English left: {len(left)} (left_{lang}.local.tsv)")
print(f"split differently: {len(shape)} {shape[:10]}")
