"""French version of tools/translate/aadr_places/translate.py. It does not read the AADR database: the
texts to translate are the keys of ui/src/i18n/places/es.json (the places of the AADR that change when
translated). Tables in tools/translate/fr/places/: parts.tsv, names.tsv, countries.tsv, kinds.tsv,
whole.tsv, keep.txt (same formats as the Spanish ones).

Usage: python -I -X utf8 tools/translate/fr/places_fr.py [--write]
"""
import json
import os
import re
import sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", ".."))
d = os.path.join(here, "places")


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

FEMININE = {"région", "province", "ville", "île", "côte", "grotte", "vallée", "rivière", "plaine", "baie", "péninsule", "colline",
            "nécropole", "ferme", "église", "abbaye", "steppe", "tombe", "carrière", "commune", "paroisse", "préfecture",
            "municipalité", "gouvernorat", "république", "communauté", "caverne", "ciste", "régence", "unité", "mer",
            "montagne", "rive", "zone", "cuvette", "forêt", "réserve", "décharge", "rue"}
MASCULINE = {"district", "comté", "département", "oblast", "kraï", "raïon", "village", "site", "cimetière", "mont", "lac", "désert",
             "bassin", "château", "fort", "tertre", "tumulus", "cairn", "kourgane", "oppidum", "abri", "amas", "golfe", "détroit",
             "cap", "palais", "champ", "monastère", "plateau", "réservoir", "parc", "établissement", "arrondissement", "canton",
             "État", "ulus", "fleuve", "delta", "cours", "pays", "mont", "bord", "nord", "sud", "est", "ouest", "centre", "établissement"}
PLURAL = {"îles", "collines", "grottes", "monts", "cairns", "hébrides"}
VOWEL = re.compile(r"^[AEIOUÀÂÄÉÈÊËÎÏÔÖÙÛÜŒaeiouàâäéèêëîïôöùûüœ]")
# countries said with the masculine article (the rest of the countries are feminine when they end in e)
MASC_COUNTRY = {"Mexique", "Cambodge", "Mozambique", "Zimbabwe", "Belize", "Suriname", "Cap-Vert", "Népal", "Bangladesh", "Pakistan",
                "Afghanistan", "Kazakhstan", "Ouzbékistan", "Tadjikistan", "Kirghizistan", "Turkménistan", "Azerbaïdjan", "Japon",
                "Canada", "Brésil", "Pérou", "Chili", "Portugal", "Maroc", "Sénégal", "Mali", "Niger", "Tchad", "Kenya", "Cameroun",
                "Congo", "Gabon", "Ghana", "Nigeria", "Soudan", "Soudan du Sud", "Yémen", "Liban", "Viêt Nam", "Laos", "Danemark",
                "Luxembourg", "Royaume-Uni", "Botswana", "Malawi", "Rwanda", "Burundi", "Togo", "Bénin", "Burkina Faso", "Liberia",
                "Lesotho", "Swaziland", "Eswatini", "Zambie_", "Bhoutan", "Brunei", "Sri Lanka_", "Koweït", "Qatar", "Oman",
                "Panama", "Salvador", "Honduras", "Nicaragua", "Guatemala_", "Paraguay", "Uruguay", "Venezuela_", "Guyana",
                "Monténégro", "Kosovo", "Tibet", "Zaïre", "Irak", "Iran", "Maghreb", "Sahara occidental", "Sri Lanka"}
PLURAL_COUNTRY = {"États-Unis", "Pays-Bas", "Philippines", "Émirats arabes unis", "Maldives", "Seychelles", "Comores", "Bahamas",
                  "Îles Salomon", "Îles Féroé", "Bermudes"}
COUNTRY_VALUES = set(COUNTRIES.values())


def is_country(x):
    return x in COUNTRY_VALUES


def of(x):
    """«de» before a translated place: «du village de X», «de la ville de X», «de la Chine», «d’Édimbourg»."""
    w = x.split(" ", 1)[0]
    wl = w.lower() if w not in ("État",) else w
    if is_country(x):
        if x in PLURAL_COUNTRY:
            return "des " + x
        if x in MASC_COUNTRY or (not x.endswith("e") and not x.endswith("ie")):
            if x in {"Israël", "Chypre", "Malte", "Monaco", "Singapour", "Hong Kong", "Cuba", "Haïti", "Madagascar", "Oman"} or " " in x and x.startswith("Sri"):
                pass
            if VOWEL.match(x):
                return "de l’" + x
            return "du " + x
        if VOWEL.match(x):
            return "de l’" + x
        return "de la " + x
    if wl in PLURAL:
        return "des " + x
    if wl in FEMININE:
        return ("de l’" if VOWEL.match(w) else "de la ") + x
    if wl in MASCULINE:
        return ("de l’" if VOWEL.match(w) else "du ") + x
    if x.startswith(("le ", "la ", "les ")):
        art, rest = x.split(" ", 1)
        return {"le": "du ", "la": "de la ", "les": "des "}[art] + rest
    if VOWEL.match(x):
        return "d’" + x
    return "de " + x


def name(n):
    """A proper name in the language when it has an established one."""
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t:
            return t[n2]
    return n2


DIRS = {"north": "nord", "south": "sud", "east": "est", "west": "ouest", "northeast": "nord-est", "northwest": "nord-ouest",
        "southeast": "sud-est", "southwest": "sud-ouest", "north-east": "nord-est", "north-west": "nord-ouest", "south-east": "sud-est",
        "south-west": "sud-ouest", "central": "centre", "northern": "nord", "southern": "sud", "eastern": "est", "western": "ouest",
        "northeastern": "nord-est", "northwestern": "nord-ouest", "southeastern": "sud-est", "southwestern": "sud-ouest"}
DIR = "|".join(sorted(DIRS, key=len, reverse=True))


def known(x):
    return x in NAMES or x in COUNTRIES or kind(x) is not None


def fill(template, n):
    n0 = n
    n = part(n) if n not in NAMES and n not in COUNTRIES and kind(n) is not None else name(n)
    if n == n0 and ENGLISH.search(n):
        FLAGGED.append(n0)
    if "de {n}" in template:
        if is_country(n) or n.startswith(("le ", "la ", "les ")) or n.split(" ", 1)[0].lower() in PLURAL | FEMININE | MASCULINE and " " in n:
            return template.replace("de {n}", of(n))
        # elision before a vowel: «île d’Orkney»
        if VOWEL.match(n):
            return template.replace("de {n}", "d’" + n)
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
            return f"{d_} {of(part(rest))}"
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m:
        return f"à {m.group(1)} km au {DIRS[m.group(2).lower()]} {of(part(m.group(3)))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return f"près {of(part(m.group(1)))}"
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


es = json.load(open(os.path.join(root, "ui/src/i18n/places/es.json"), encoding="utf-8"))
out, left, shape = {}, {}, []
for loc in es:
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

with open(os.path.join(here, "places_left.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
        f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
print(f"{len(out)} of {len(es)} places change; parts with English left: {len(left)}; split differently: {len(shape)} {shape[:5]}")
# places that are only in es.json because of Spanish (an exonym) and stay equal in French are left out of the table
print("keys in es.json that stay unchanged in French:", len(es) - len(out))
if "--write" in sys.argv:
    dest = os.path.join(root, "ui/src/i18n/places/fr.json")
    with open(dest, "w", encoding="utf-8", newline="\n") as f:
        json.dump({k: out.get(k, k) for k in es}, f, ensure_ascii=False, indent=0)
        f.write("\n")
    print("written", dest)

